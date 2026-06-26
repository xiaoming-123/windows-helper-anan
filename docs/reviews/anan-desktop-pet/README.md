---
review: anan-desktop-pet
scope: 桌宠形象与互动能力（形象/升级/走动/分区交互）
created: 2026-06-26
updated: 2026-06-26
status: in-progress
---

# 桌面助手「安安」桌宠升级 · 设计总览

> 架构顾问视角的方案集。本文档同步**设计意图**与**当前实现**（以代码为准）。

## Executive Summary

当前桌宠为 **双窗架构**：`mascot` 窗（180×222）承载 **`AnanRenderer`**；`chat` 窗（300×300）为跟随桌宠的对话气泡。对话经 **OpenClaw Gateway**（agent `desktop-helper`）流式返回；Rust 侧抽取情感/动作标签驱动形象；回复完成后 **Edge TTS** 驱动口型。

| 功能 | 状态 | 说明 |
|---|---|---|
| ① 卡通形象 | ✅ | `AnanRenderer` iRobot 风 Canvas 2D |
| ② 手脚/表情/口型 | 🔶 | 7 表情 + TTS lipSync + 动作标签；Motion 写死在代码 |
| ③ 桌面漫游 | 🔶 | 2D 随机走动 + 托盘开关；无 Fall/跨屏 |
| ④ 分区点击 LLM | 🔶 | `tap` + 6 区域 + `send_interaction`；无 long_press/stroke |

## 文档索引

| 编号 | 文档 | 目标功能 |
|---|---|---|
| 01 | [卡通形象设计](01-character-design.md) | ① 形象 |
| 02 | [形象升级](02-avatar-upgrade.md) | ② 手脚/表情/口型 |
| 03 | [桌面漫游](03-desktop-roaming.md) | ③ 走动 |
| 04 | [分区互动](04-region-interaction.md) | ④ 分区点击 |

## 当前架构

```mermaid
flowchart TB
  subgraph Front[Vue3 双 WebView]
    Mascot[MascotView]
    Chat[ChatView + ChatPanel]
    Renderer[AnanRenderer]
    Roam[useRoam]
    Actions[useAvatarActions]
    Tts[useTts]
    Store[agent store]
  end
  subgraph Back[Rust + OpenClaw]
    Cmd[commands]
    Agent[agent ANAN_PERSONA]
    OC[openclaw/client]
    GW[Gateway]
    Tray[托盘]
  end
  Mascot --> Renderer
  Mascot --> Roam
  Mascot --> Store
  Chat --> Store
  Store --> Cmd --> Agent --> OC --> GW
  OC -->|agent://stream| Store
  OC -->|avatar://*| Mascot
  Store -->|tts://speak| Tts --> Renderer
  Tray --> Mascot
```

## 关键代码

| 模块 | 路径 |
|---|---|
| 渲染 | `src/avatar/AnanRenderer.ts` |
| 桌宠 | `src/views/MascotView.vue` |
| 气泡 | `src/views/ChatView.vue` |
| 状态 | `src/stores/agent.ts` |
| 漫游 | `src/composables/useRoam.ts` |
| 动作 | `src/composables/useAvatarActions.ts` |
| 跟随 | `src/composables/windowSync.ts` |
| TTS | `src/composables/useTts.ts` |
| Persona | `src-tauri/src/agent/mod.rs` |
| 标签抽取 | `src-tauri/src/openclaw/client.rs` |

## 全局事件（跨 mascot / chat 同步）

| 事件 | 生产者 | 消费者 |
|---|---|---|
| `agent://stream` | OpenClaw client | agent store → ChatPanel |
| `ui://turn` | agent store | 双窗 busy/清空/TTS |
| `avatar://expression` | OpenClaw client | MascotView → setExpression |
| `avatar://action` | OpenClaw client | useAvatarActions |
| `tts://speak` / `stop` | agent store | MascotView → speak/lipSync |
| `gateway://status` | supervisor | GatewayStatusBar |
| `tool://consent` | approval | ConsentDialog |
| `tray://*` | Rust 托盘 | MascotView 漫游/对话/复位 |
| `chat://placement` | windowSync | ChatView 气泡朝向 |
| `chat://shown` | windowSync | ChatPanel 聚焦输入 |

## 标签约定（LLM → 形象）

**情感**（Persona + `extract_embedded_tags`）：  
`[neutral]` `[happy]` `[shy]` `[surprise]` `[think]` `[sad]` `[sleepy]`

**动作**（`useAvatarActions` 映射）：

| 标签 | 效果 |
|---|---|
| `[action:turn_left]` / `turn_right` | 朝向 |
| `[action:walk]` / `walk_on` | 开启漫游 |
| `[action:walk_off]` / `stop` | 停止漫游 |
| `[action:wave]` / `reach` | 挥手 |
| `[action:sit]` | 坐下 |
| `[action:stand]` / `idle` | 站起/待机 |

## 交互时序（单击桌宠）

1. `hitRegion(clientX, clientY)` → 区域或 null  
2. 本地 `onTouch(region, tap)` 即时表情  
3. 若对话未开 → `showChat(true)`  
4. `store.interact(region, tap)` → `send_interaction` → OpenClaw  
5. 流式回复 → 标签驱动表情/动作 → 结束 TTS 口型  

双击：开合对话（`useWindowDrag`）。

## 后续路线图

1. Motion JSON 化、InteractionRule 配置表  
2. long_press / stroke 手势  
3. Roam Fall、跨显示器、持久化开关  
4. Live2D 适配器（用户自带模型）  
5. chat 透明区点击穿透  
