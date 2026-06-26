---
doc: 01-character-design
feature: 给桌面助手安安设计卡通形象
created: 2026-06-26
updated: 2026-06-26
status: implemented
---

# 01 · 卡通形象设计「安安」

## 目标与定位

把占位小球升级为一个**有记忆点、可被骨架驱动**的卡通桌宠。安安既是助手名也呼应用户签名「以如常为喜，以如愿为安」——气质应是**温和、安静、略带哲思的小伙伴**。

> 约束：不内置版权角色；默认形象须为**原创、可商用**资产。

## 实现状态 ✅

当前默认形象为 **`AnanRenderer`**（`src/avatar/AnanRenderer.ts`），Canvas 2D 参数化自绘：

| 维度 | 落地设定 |
|---|---|
| 视觉参考 | 英雄联盟蒸汽机器人 iRobot 皮肤 |
| 壳体 | 白/银金属渐变（`#fafafa` / `#e8e8ed` / `#c8c8d0`） |
| 面屏 | 黑色矩形（`#1a1a1c`） |
| 眼睛/嘴 | 青蓝 LED 发光（`#00c8ff`），口型由 `lipSync` 驱动 |
| 关节 | 科技蓝（`#0066aa` / `#00b8ff`） |
| 标志特征 | 头顶天线 + 发光球；胸口核心指示灯 |
| 画布 | 逻辑 160×192（含 TOP_PAD=12），2× 高清渲染 |
| 应用图标 | ✅ `src-tauri/icons/icon.png` + `public/favicon.svg` |

已移除的实验路线：`SpriteRenderer`（精灵图）、`VrmRenderer`（three.js/VRM）及对应大体积素材。

## 角色设定（设计意图）

| 维度 | 设定 |
|---|---|
| 名称 | 安安（An'an） |
| 性格 | 沉静、好奇、贴心；说话慢条斯理，偶尔呆萌 |
| 体型 | Q 版二头身，圆润无尖角 |
| 气质 | 温和科技伙伴，非张扬吉祥物 |

> 注：初版设计文档曾规划「蓝球 + 呆毛」路线；落地时改为 iRobot 风机器人，更契合助手/科技定位且部件分层更清晰。

## 形象路线选型

| 方案 | 状态 | 评价 |
|---|---|---|
| **A 自绘参数化骨架（Canvas）** | ✅ **当前默认** | 零授权、可控、与 160px 窗体契合 |
| B Live2D Cubism | 未接入 | 可插拔适配器，用户自带模型 |
| C DragonBones / Spine | 未接入 | 备选 |
| D 帧序列精灵图 | 已废弃 | 曾实验后删除 |

## 部件拆分（AnanRenderer 已实现）

```
安安/
├─ 天线 + 发光球
├─ 头部壳体 + 黑色面屏
├─ 眼睛×2（LED 圆，可眨/表情变体）
├─ 嘴（口型集：闭/微张/说话）
├─ 身体壳体 + 胸口核心灯
├─ 手臂×2（上臂+前臂，挥手/走路摆臂）
├─ 腿脚×2（走路交替、坐姿）
└─ 地面阴影
```

锚点与 `setFacing` 水平镜像已用于走动朝向。

## 表情集

| 标签 | 实现 |
|---|---|
| `neutral` | ✅ |
| `happy` | ✅ |
| `shy` | ✅ |
| `surprise` | ✅ |
| `think` | ✅ |
| `sad` | ✅ |
| `sleepy` | ✅ |

由 LLM 内联 `[happy]` 等标签 → 后端 `extract_embedded_tags` → `avatar://expression` 事件驱动。

## 交付物

| 项 | 状态 |
|---|---|
| 默认渲染器 `AnanRenderer` | ✅ |
| 应用/托盘图标集 | ✅ `npm run tauri icon src-tauri/icons/icon.png` |
| Web favicon | ✅ `public/favicon.svg` |
| 排除规则 | ✅ `.gitignore` / `.cursorignore` |
| 分层 SVG 源文件 | ⏳ 可选（当前参数化绘制，无独立 SVG 资产） |
| Live2D `.moc3` | ⏳ 适配器阶段 |

## 后续改进

- 引入 `AvatarProfile` 配置（色板/部件参数/命中区），减少硬编码。
- Motion/Pose 从代码抽离为 JSON，便于调参换肤。
