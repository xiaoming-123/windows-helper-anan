---
doc: 03-desktop-roaming
feature: 桌面随意走动、可开关
created: 2026-06-26
updated: 2026-06-26
status: in-progress
---

# 03 · 桌面漫游（可开关）

## 实现对照

| 项 | 设计 | 当前状态 |
|---|---|---|
| 窗体 | 多窗：mascot + chat | ✅ `tauri.conf.json` 双窗 |
| mascot 尺寸 | ~160×200 | ✅ 180×222 |
| chat 跟随 | 展开时贴 mascot | ✅ `windowSync.ts` |
| 漫游 | 2D 随机目标点 | ✅ `useRoam.ts` |
| 开关 | 系统托盘 + LLM 动作标签 | ✅ `tray://roam-toggle` + `[action:walk_on/off]` |
| Gateway | 对话时自动托管 | ✅ 漫游与 Gateway 独立；桌宠启动时 supervisor 拉起 Gateway |
| 拖拽衔接 | 拖拽暂停漫游 | ✅ `MascotView` pause/resume |
| 对话冲突 | 展开对话暂停漫游 | ✅ `roam.setPaused(true)` |
| Fall 下落 | 拖拽释放空中落地 | ⏳ 未实现 |
| 跨显示器 | 相邻屏工作区 | ⏳ 单显示器 |
| 边缘 Sit | 到边坐下 | ⏳ 仅随机停走 |

## 当前 RoamEngine 行为

`createRoamEngine`（`src/composables/useRoam.ts`）简化状态机：

```mermaid
stateDiagram-v2
  [*] --> Off
  Off --> Walking: enable()
  Walking --> Walking: 到达目标→随机新目标
  Walking --> Off: disable()
  Walking --> Paused: 拖拽/展开对话/动作标签
  Paused --> Walking: resume
```

- 在当前显示器**工作区**内随机选目标 `(x, y)`，匀速移动 mascot 窗。
- 每 tick 调用 `setFacing` + `playMotion("walk")`。
- 速度/间隔可配置于引擎内部常量（待抽 `RoamConfig` 持久化）。

## 开关入口 ✅

| 入口 | 项 |
|---|---|
| 托盘菜单 | 桌面漫游 / 显隐对话 / 回到原位 / 退出 |
| 动作标签 | `[action:walk_on]` / `[action:walk_off]` / `[action:stop]` |
| LLM 对话 | 可指示安安开始/停止走动 |

事件：`tray://roam-toggle`、`tray://toggle-chat`、`tray://reset-position`。

## 与拖拽的衔接 ✅

- `useWindowDrag` 保留单击/双击/拖拽识别。
- 拖拽中 `roam.setPaused(true)`；释放后若对话未展开则恢复。
- `captureHomePosition` + `resetWindowPosition` 支持「回到原位」。

## 待完成

| 类型 | 建议 | 复杂度 |
|---|---|---|
| `RoamConfig` 持久化 | 速度/开关状态重启保留 | S |
| `Fall` 状态 | 拖拽释放空中→落地缓冲 | M |
| 跨显示器工作区 | 相邻屏边界检测 | M |
| 边缘 `sit` | 抵达屏幕边坐下歇会 | S |
| 窗口移动 command | 目前前端直接调 Tauri window API | 可选 |

## 风险（仍有效）

- 逐帧移动窗口可能轻微卡顿：已节流到合理 tick 频率。
- 透明窗非形象区域可能拦截点击：mascot 窗已尽量贴合形象尺寸。
