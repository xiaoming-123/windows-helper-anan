---
doc: 02-avatar-upgrade
feature: 升级桌宠——有手有脚、表情丰富、口型与对话匹配
created: 2026-06-26
updated: 2026-06-26
status: implemented
---

# 02 · 形象升级：手脚 / 表情 / 口型

依赖 [01 形象设计](01-character-design.md)。本篇描述「动起来」的设计与**当前落地**。

## 实现对照

| 能力 | 设计目标 | 当前状态 |
|---|---|---|
| 身体 | 头身手脚骨架 | ✅ `AnanRenderer` 完整部件 |
| 表情 | 7+ 表情，LLM 驱动 | ✅ 7 表情 + `[tag]` 流式抽取 |
| 口型 | `lipSync(0..1)` | ✅ Edge TTS + WebAudio RMS |
| 动作 | `playMotion` 动作集 | ✅ idle/wave/walk/sit/stand/reach + 动作标签 |
| 朝向 | `setFacing` | ✅ 走动/转身 scaleX 缓动 |
| 接口 | `AvatarRenderer` 对齐 | ✅ 含 `lipSync`/`setFacing`/`hitRegion`/`onTouch` |

## 接口（已实现）

```ts
// src/avatar/AvatarRenderer.ts
export interface AvatarRenderer {
  load(container: HTMLElement): Promise<void>;
  destroy(): void;
  playMotion(name: string): void;
  setExpression(name: string): void;
  setSpeaking(speaking: boolean): void; // 兼容：lipSync(0.6/0)
  lipSync(level: number): void;
  setFacing(dir: "left" | "right"): void;
  hitRegion(x: number, y: number): HitRegion | null;
  onTouch(region: HitRegion, gesture: string): void;
}
```

## 一、有手有脚（骨架驱动）✅

`AnanRenderer` 按部件 transform 插值绘制：

| Motion | 状态 | 触发 |
|---|---|---|
| `idle` | ✅ | 默认，呼吸+眨眼 |
| `wave` | ✅ | 打招呼 / `[action:wave]` |
| `walk` | ✅ | 漫游 / `[action:walk]` |
| `sit` | ✅ | `[action:sit]` |
| `stand` | ✅ | 从坐姿恢复 |
| `reach` | ✅ | `[action:reach]` |
| `turn_left` / `turn_right` | ✅ | 动作标签，scaleX 缓动转身 |

⏳ 待补：`nod`/`shake`/`jump`/`fall`/`think` 专用姿态；Motion 数据化（JSON）。

## 二、表情丰富（LLM 情感标签）✅

```mermaid
sequenceDiagram
  participant LLM as 安安(LLM)
  participant Rust as openclaw/client.rs
  participant Front as MascotView + AvatarStage
  LLM-->>Rust: "我想想哦[think]…好啦[happy]"
  Rust->>Rust: extract_embedded_tags，文本去标签
  Rust-->>Front: avatar://expression
  Front->>Front: setExpression('think') → 'happy'
```

- Persona：`src-tauri/src/agent/mod.rs` 注入标签约定。
- 动作标签：`[action:walk|wave|sit|…]` → `avatar://action` → `useAvatarActions`。

## 三、口型与对话匹配 ✅

| 级别 | 状态 | 实现 |
|---|---|---|
| L1 文本节拍 | ⏳ | 可用 token 速率驱动，当前未默认启用 |
| **L2 音频幅度** | ✅ | `useTts` → `synthesize_tts` → AnalyserNode → `lipSync`；失败静默回退 |
| L3 音素 viseme | ⏳ | 依赖 TTS 音素时间戳 |

回复结束：`ui://turn end` → `tts://speak`（`prepareSpeakText` 去标签）→ `MascotView.speak` → `lipSync`。

## 业务模块建议（更新）

| 类型 | 建议 | 状态 |
|---|---|---|
| `extract_embedded_tags` + 事件 | 表情/动作与文本解耦 | ✅ |
| `lipSync` + TTS | 真口型 | ✅ |
| Motion/Pose JSON 配置 | 便于调参 | ⏳ |
| `EmotionTagParser` 独立模块 | 从 client.rs 拆分 | ⏳ 可选 |

## 风险（仍有效）

- 自绘动作手感依赖关键帧打磨。
- TTS 依赖 WebView2 音频与 CSP `media-src blob:`（已配置）。
