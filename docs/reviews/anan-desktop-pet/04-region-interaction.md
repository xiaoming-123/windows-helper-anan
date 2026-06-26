---
doc: 04-region-interaction
feature: 点击身体不同区域 → 不同 LLM 反馈
created: 2026-06-26
updated: 2026-06-26
status: in-progress
---

# 04 · 分区点击的 LLM 互动

## 实现对照

| 项 | 设计 | 当前状态 |
|---|---|---|
| 命中区域 | head/face/belly/core/hand/foot | ✅ `AnanRenderer.hitRegion` |
| 手势 | tap/long_press/stroke/drag | 🔶 仅 `tap` |
| L0 本地反馈 | 即时 motion+expression | ✅ `onTouch` 临时表情 |
| L1 LLM 反馈 | send_interaction | ✅ `store.interact` → Rust |
| 规则表 | InteractionRule JSON | ⏳ 逻辑在 agent prompt |
| 冷却/去抖 | 防刷 LLM | ⏳ 待加 |

## 当前链路 ✅

```mermaid
sequenceDiagram
  participant U as 用户
  participant M as MascotView
  participant R as AnanRenderer
  participant S as agent store
  participant B as send_interaction
  U->>M: 单击形象
  M->>R: regionAtClient(x,y)
  R-->>M: region (或 null)
  M->>R: onTouch(region, tap) 本地反馈
  M->>S: interact(region, tap)
  S->>B: invoke send_interaction
  B-->>S: 流式回复 + 情感标签
```

- 无命中区域时回落 `store.greet()`。
- 单击时若对话未展开，自动 `showChat(true)` 以便看到回应。

## 命中区域（已实现）

`AnanRenderer.hitRegion(x, y)` 按画布坐标返回：

| 区域 | 语义 |
|---|---|
| `head` | 头部/天线 |
| `face` | 面屏 |
| `belly` | 躯干 |
| `core` | 胸口核心灯 |
| `hand` | 手臂 |
| `foot` | 腿部 |

⏳ 区域边界随动作 transform 同步更新（当前为静态近似矩形）。

## 手势（待扩展）

| 手势 | 状态 | 说明 |
|---|---|---|
| `tap` | ✅ | 单击，位移低于阈值 |
| `long_press` | ⏳ | ~600ms 按住 |
| `stroke` | ⏳ | 小幅来回移动 |
| `drag` | 🔶 | 大位移走拖拽逻辑，未单独语义化 |

## 双层反馈设计（L0 + L1）

L0 本地：`onTouch` 按区域播短暂表情（如 head→happy）。

L1 LLM：`send_interaction` → `agent::handle_interaction` → `interaction_prompt(region, gesture)` 组装系统提示（非 if-else 意图树，仅 localization 映射）→ OpenClaw agent。

⏳ 待引入 `InteractionRule` 配置表（见下方示例），替代 prompt 内硬编码描述。

```jsonc
{
  "head:stroke":  { "motion": "happy_shake", "expr": "shy", "cooldownMs": 4000,
                    "prompt": "用户温柔地摸了摸你的头…" },
  "belly:tap":    { "motion": "twist", "expr": "surprise", "cooldownMs": 4000,
                    "prompt": "用户戳了戳你的肚子…" }
}
```

## 待完成

| 类型 | 建议 | 复杂度 |
|---|---|---|
| `long_press` / `stroke` 识别 | 扩展 `useWindowDrag` | S |
| `InteractionRule` 配置 | 去 if-else、可热改 | M |
| 冷却/去抖 | 同区域短时只 L0 | S |
| 命中区随 Motion 同步 | 避免「摸不准」 | M |

## 风险（仍有效）

- 点击穿透(03) 与「可被摸」冲突：mascot 窗实心区接收点击。
- LLM 情感标签质量依赖 Persona 提示。
