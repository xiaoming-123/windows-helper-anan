---
review: 2026-06-windows-desktop-assistant-architecture
scope: full-project (greenfield)
created: 2026-06-25
status: draft
---

## 进度

- [x] 1 收集上下文
- [x] 2 可行性评估与技术选型
- [x] 3 开源对标
- [x] 4 业务模块功能建议
- [x] 5 灵感与路线图
- [x] 6 交付报告

## Executive Summary

可行性 **高**：你描述的「桌面形象 + 大模型对话 + 自然语言操控电脑（找文件/开程序/建文件/跑脚本）+ 语音」在 2026 年已是成熟开源拼装件，核心工作量是**集成、UX 与安全管控**，不是技术攻关。建议技术栈 **Tauri 2（Rust 核 + Vue3/TS 前端）**：透明置顶窗承载桌宠、Web 前端天然支持「形象可插拔」（Live2D / VRM / 3D / 精灵图）、Rust 核做 Windows 自动化与高性能常驻。架构主线应是 **"LLM 大脑 + MCP 工具手脚" 的 Agent 循环**，而非给每个意图写死分支——直接复用 Windows-MCP / Terminator 等成熟工具服务器。**最大风险是安全**：LLM 执行脚本/操控系统属 RCE 级能力（对标项目已出现过 RCE CVE），权限/确认/审计/沙箱必须是第一公民，而非事后补丁。Top 3 行动：① 定 Tauri 技术栈与形象渲染抽象层；② 搭 Agent + MCP 工具调用最小闭环（开程序/搜文件/建文件三件套带确认）；③ 先行设计权限与审计框架。

## 实现进度（2026-06-26）

> 绿场评审后的**首版可运行产物**已落地，下表对照原建议与当前代码。

| 模块 | 评审建议 | 当前状态 |
|------|----------|----------|
| 桌宠窗 | 透明置顶 + 拖拽 + 托盘 | ✅ 双窗 mascot/chat + 托盘四菜单 |
| 形象 | `AvatarRenderer` 可插拔 | ✅ `AnanRenderer` Canvas 2D（iRobot 风机器人） |
| Agent | MCP / function-calling 循环 | 🔶 **OpenClaw Gateway** 统一对话与工具；无自研 Router |
| LLM | OpenAI 兼容抽象 | ✅ 经 OpenClaw → 局域网 llama.cpp |
| 流式 UI | 气泡流式输出 | ✅ `agent://stream` + 思考区 |
| 情感/动作 | 标签驱动表情 | ✅ `[happy]` / `[action:wave]` 后端抽取 |
| TTS 口型 | Edge TTS + lipSync | ✅ `synthesize_tts` + WebAudio RMS |
| 记忆 | SQLite | ✅ `memory.sqlite` 会话历史；无向量检索 |
| 权限 | 危险操作确认 | ✅ OpenClaw approval → `ConsentDialog` |
| 审计 | 操作日志 | 🔶 DB 有 `audit_log` 表；**无前端审计页** |
| 语音 ASR | 唤醒 + 流式 STT | ⏳ 未接入 |
| 系统操控 | Windows-MCP / Terminator | ⏳ 待 OpenClaw MCP 挂载（P4） |
| 自研三件套 | search/open/create | ⏳ 已移除，能力收敛至 OpenClaw |

详见 [`README.md`](../../README.md)、[`docs/reviews/anan-desktop-pet/`](anan-desktop-pet/README.md)、[`docs/features/openclaw-integration-plan.md`](../features/openclaw-integration-plan.md)。

## 评审范围与目标

| 项 | 内容 |
|----|------|
| 范围 | 全新项目（绿场）：Windows 桌面 AI 助手 / 桌宠 |
| 用户目标 | 评估可行性、设计系统架构、补充功能 |
| 约束 | 已替换 `.cursor/rules` 为桌面助手项目约束（2026-06-25） |
| 未覆盖 | 商业化/授权细节（Live2D 商用许可需另议）、具体 UI 视觉稿、模型微调 |

> 已确认决策（2026-06-25）：① 技术栈采用 **Tauri 2（Rust+Vue3/TS）**；② LLM/语音 **本地优先**；③ **脚本执行纳入 MVP**（高价值高风险，强管控）；④ 已**替换 `.cursor/rules`**；⑤ **优先复用开源**（Windows-MCP/Terminator、Live2D/VRM、sherpa-onnx/Whisper/Edge TTS）。

## 架构全景

### 系统上下文图

```mermaid
flowchart TB
  User[用户：语音/文字/点击桌宠] --> Shell

  subgraph Desktop[Tauri 2 桌面应用]
    Shell[透明置顶窗 / 托盘]
    subgraph FE[前端 Vue3 + TS]
      Avatar[形象渲染层<br/>Live2D / VRM / 3D / 精灵]
      ChatUI[对话气泡 / 设置面板]
    end
    subgraph Core[Rust 核心]
      Agent[Agent 编排<br/>意图→工具调用循环]
      Perm[权限 / 确认 / 审计]
      MemSvc[记忆与上下文服务]
      MCPClient[MCP 客户端]
    end
  end

  Agent --> LLM[(LLM Provider<br/>Ollama/OpenAI 兼容/Claude)]
  Agent --> Voice[语音 Sidecar<br/>ASR 唤醒+VAD / TTS+口型]
  MCPClient --> WinMCP[Windows-MCP / Terminator<br/>点击/输入/截屏/PowerShell]
  MCPClient --> FsMCP[文件系统工具<br/>搜索/读写/创建]
  MCPClient --> AppMCP[进程/程序工具<br/>启动/关闭/列举]
  MemSvc --> DB[(SQLite + 向量索引)]
  Perm -.拦截.-> MCPClient
```

### Agent 主循环（核心心智模型）

```mermaid
sequenceDiagram
  participant U as 用户
  participant A as Agent(Rust核)
  participant L as LLM
  participant P as 权限层
  participant T as MCP工具
  U->>A: "把桌面的报告整理到 D:\归档 并打开"
  A->>L: 系统提示 + 工具清单 + 历史 + 用户输入
  L-->>A: tool_call: search_files / move_file / open_path
  A->>P: 风险评估(写/删/执行?)
  P-->>U: 危险操作弹窗确认(可预览 diff/dry-run)
  U-->>P: 同意
  P->>T: tools/call 执行
  T-->>A: 结果
  A->>L: 回填结果 → 继续或收尾
  L-->>A: 自然语言答复 + 表情/动作标签
  A->>U: 桌宠播报(TTS+口型) + 文字
```

### 分层诊断（绿场：现状=空白，重点给建议与优先级）

| 维度 | 现状 | 关键决策 / 风险 | 建议 | 优先级 |
|------|------|------|------|--------|
| 形象渲染 | 无 | 形象未定（球/卡通/3D/宠物） | 抽象 `AvatarRenderer` 接口，先 Live2D（生态成熟），预留 VRM/精灵/3D 适配器 | P0 |
| Agent 编排 | 无 | 用「工具调用循环」还是「写死意图」 | 必须走 function-calling/MCP，禁止 if-else 意图树 | P0 |
| 工具/能力层 | 无 | 自研 vs 复用 MCP 生态 | 复用 Windows-MCP/Terminator；自研只做差异化封装 | P0 |
| 安全/权限 | 无 | LLM 可执行脚本=RCE 级 | 权限分级+确认+审计+沙箱，作为第一公民 | P0 |
| 语音 | 无 | 本地 vs 云、延迟、打断 | Sidecar 进程：sherpa-onnx/Whisper(ASR)+Edge TTS；支持唤醒词与 barge-in | P1 |
| 记忆/上下文 | 无 | 上下文窗口溢出、人设漂移 | 短期会话 + 长期(语义/情景/反思)分层；SQLite+向量 | P1 |
| LLM 接入 | 无 | 供应商绑定 | 统一 OpenAI 兼容抽象，支持 Ollama 本地与云端切换 | P0 |
| 配置/扩展 | 无 | 能力如何增量扩展 | MCP Server 注册表 + 插件/MOD 机制 | P2 |
| 可观测 | 无 | 出错难定位、操作不可追溯 | 操作审计日志 + 任务历史 + 错误面板 | P1 |
| 打包/更新 | 无 | 常驻应用体积/自更新 | Tauri 内置 updater；Sidecar 按需下载 | P2 |

### 可行性结论与风险矩阵

| 风险 | 等级 | 说明 | 缓解 |
|------|------|------|------|
| 安全（RCE/误删/隐私） | **高** | LLM 直接操控系统、执行脚本；对标 Windows-MCP 曾因通配 CORS 致 RCE（GHSA-vrxg-gm77-7q5g） | 权限分级、危险操作强确认、dry-run 预览、操作审计、默认最小权限、敏感目录黑名单 |
| 意图误解→错误操作 | 中 | 自然语言歧义导致执行错文件 | 二次确认 + 预览 + 可撤销(回收站/快照) + 结构化参数回显 |
| 语音延迟与打断体验 | 中 | 端到端延迟影响"像助手" | 流式 ASR/TTS、并行合成、VAD barge-in |
| 形象资产授权 | 中 | Live2D 商用许可、模型版权 | 仅内置中性免费默认形象，用户自带（对标 Warashi 做法） |
| 本地资源占用 | 低-中 | 常驻 + 本地模型吃内存 | Tauri 轻量；重模型走云或按需；CPU/GPU 可选 |
| 跨应用自动化稳定性 | 中 | UIA 树随应用变化易脆 | 优先 UIA(语义)而非坐标点击；失败重试与回报 |

## 开源对标

### Open-LLM-VTuber（基座参考，必看）

- 链接：https://github.com/Open-LLM-VTuber/Open-LLM-VTuber ｜ 约 11.8k★，Python，活跃（2026 持续更新）
- 值得借鉴：模块化的 LLM/ASR/TTS 适配矩阵（Ollama/OpenAI/Claude…；Whisper/FunASR/sherpa-onnx…；Edge TTS/GPT-SoVITS…）；**桌宠透明背景 + 全局置顶**；语音打断、主动说话、视觉感知（截屏/摄像头）。
- 不适合：纯陪伴 VTuber 定位，**缺少"操控电脑"的工具执行层**；Python 桌面打包与系统集成较弱。
- 迁移建议：把它当作"语音+形象"能力的功能蓝本与适配器清单参考，但 Agent/工具层我们自建。

### Kokoro Engine（架构形态最接近）

- 链接：https://github.com/chyinan/Kokoro-Engine ｜ React+TS+**Rust+Tauri v2**+SQLite
- 值得借鉴：定位为"桌面角色**运行时**"而非聊天壳；**MOD（HTML/JS+QuickJS）+ MCP Servers** 双扩展；本地优先记忆、情感状态、模型热切换、视线追踪/桌面浮窗。
- 不适合：扩展体系偏重，MVP 不必一步到位。
- 迁移建议：直接采用其技术形态（Tauri2+SQLite+MCP），扩展机制后置到 Strategic Bets。

### MeuxCompanion（记忆与关系系统参考）

- 链接：https://github.com/meet447/MeuxCompanion ｜ Tauri 2，Live2D + VRM
- 值得借鉴：**分层记忆（语义/情景/反思）**、关系状态（信任/好感/情绪）、按句情感标签驱动表情、**并行 TTS 降延迟**、mini 透明浮窗。
- 不适合：关系养成偏陪伴向，对"效率助手"是加分非核心。
- 迁移建议：记忆分层设计可直接借鉴；VRM 作为 3D 形象适配器候选。

### Windows-MCP（CursorTouch）+ Terminator（mediar-ai）（"手脚"层，强烈建议复用）

- 链接：https://github.com/CursorTouch/Windows-MCP ｜ https://github.com/mediar-ai/terminator ｜ 均 MIT
- 值得借鉴：基于 **UI Automation（非视觉）** 暴露 Click/Type/Scroll/Screenshot/Snapshot/App/**PowerShell**/FileSystem/Process/Registry/Clipboard 等工具；Terminator 提供 35 个类型化工具与 `ui_diff_before_after` 语义增量（省 token）。
- 不适合：默认权限极大，安全敏感；Windows-MCP 历史 CVE 提示**必须包一层权限网关**。
- 迁移建议：作为 MCP Server 直接挂载，**前面加自研权限/确认/审计代理**；不要自己重写 UIA 自动化。

> MCP 趋势：2026-07-28 规范转向**无状态 + 扩展化**（Tasks 长任务、MCP Apps 沙箱 UI、`server/discover`）。新项目按 MCP 设计工具层，可平滑接入 Windows 原生 ODR（On-device Agent Registry，文件资源管理器/设置已提供官方连接器）。

## 业务模块建议

### 形象渲染（Avatar）

| 类型 | 建议 | 理由 | 参考 | 复杂度 |
|------|------|------|------|--------|
| ➕ 补充 | 定义 `AvatarRenderer` 抽象（load/playMotion/setExpression/lipSync/onTouch） | "形象不确定"→必须可插拔，先 Live2D 后扩 VRM/3D/精灵 | Kokoro/Meux | M |
| ➕ 补充 | 透明置顶/可拖拽/点击穿透/触摸反馈 桌宠窗 | 桌面助手基本体感 | Open-LLM-VTuber | M |
| 🔧 改进 | 表情/动作由 LLM 输出的情感标签驱动（`<happy>` 等） | 让形象"有反应"而非静态皮 | Meux 按句情感 | S |
| ➖ 去除 | 不内置版权角色/模型市场 | 规避 Live2D 商用授权陷阱 | Warashi | S |

### 对话与 Agent 核心

| 类型 | 建议 | 理由 | 参考 | 复杂度 |
|------|------|------|------|--------|
| ➕ 补充 | function-calling/MCP 工具调用循环 + 流式输出 | 替代硬编码意图，天然可扩展 | MCP 规范 | M |
| ➕ 补充 | 多步任务规划（拆解→逐步执行→回填） | "整理文件并打开"类组合操作 | Terminator/Agent | L |
| 🔧 改进 | 人设/System Prompt 管理（多角色切换） | 形象与性格解耦、可定制 | Kokoro 人设 | S |
| ➖ 去除 | 不写死 if-else 意图分支 | 维护爆炸、覆盖不全 | — | — |

### 能力/工具层（Skills）

| 类型 | 建议 | 理由 | 参考 | 复杂度 |
|------|------|------|------|--------|
| ➕ 补充 | MVP 三件套：搜索文件 / 打开程序 / 创建文件（带确认） | 最小可感知价值闭环 | Windows-MCP | M |
| ➕ 补充 | 挂载 Windows-MCP/Terminator 做系统操控 | 复用成熟 UIA 能力 | 二者 | M |
| ➕ 补充 | 脚本执行工具（PowerShell/Python）置于沙箱+白名单 | 高价值高风险，需强管控 | Windows-MCP PowerShell | L |
| 🔧 改进 | 工具结果结构化回显（执行了什么/影响哪些文件） | 可信与可审计 | Terminator ui_diff | S |

### 语音层

| 类型 | 建议 | 理由 | 参考 | 复杂度 |
|------|------|------|------|--------|
| ➕ 补充 | ASR：唤醒词 + VAD + 流式 STT（sherpa-onnx/Whisper） | 免手操、像助手 | Open-LLM-VTuber | L |
| ➕ 补充 | TTS：Edge TTS（零门槛起步）+ 口型同步 | 桌宠"开口说话" | Open-LLM-VTuber | M |
| 🔧 改进 | barge-in 语音打断 + 并行合成降延迟 | 自然对话体验 | Meux 并行 TTS | M |

### 记忆与上下文

| 类型 | 建议 | 理由 | 参考 | 复杂度 |
|------|------|------|------|--------|
| ➕ 补充 | 分层记忆：会话短期 + 语义/情景长期（SQLite+向量） | 记住偏好与历史操作 | Meux 三层记忆 | L |
| 🔧 改进 | 操作记忆可复用为"宏/工作流" | 重复任务一键重放 | — | M |

### 安全与权限（P0，单列强调）

| 类型 | 建议 | 理由 | 参考 | 复杂度 |
|------|------|------|------|--------|
| ➕ 补充 | 权限分级：只读/写/执行/系统级，默认最小 | 限制 LLM 越权 | MCP 人类在环 | M |
| ➕ 补充 | 危险操作强确认 + dry-run 预览 + 可撤销 | 防误删误执行 | — | M |
| ➕ 补充 | 全量操作审计日志（谁/何工具/参数/结果） | 可追溯、可回滚 | — | S |
| ➕ 补充 | 敏感路径/命令黑名单 + 脚本沙箱 | 防 RCE/越界 | Windows-MCP CVE 教训 | M |

## 灵感与路线图

### Quick Wins（1–2 周｜MVP 可演示闭环）

1. **Tauri2 桌宠外壳**：透明置顶窗 + 托盘 + 拖拽 + 单个 Live2D 形象（`pixi-live2d-display`）。
2. **对话最小闭环**：接 OpenAI 兼容/Ollama，流式气泡输出，人设可配。
3. **"会说话"**：Edge TTS + 简单口型，点击桌宠语音播报。
4. **三件套工具 + 确认弹窗**：搜索文件 / 打开程序 / 创建文件，每次执行前结构化确认。
> 目标：用户说"在桌面新建一个 todo.txt 并打开"，桌宠确认后完成并语音回报。

### Strategic Bets（1–3 月｜差异化）

1. **完整语音管线**：唤醒词 + VAD + 流式 ASR + barge-in 打断。
2. **MCP 工具生态**：挂载 Windows-MCP/Terminator，前置自研权限网关；工具可热插拔。
3. **多步任务 Agent**：组合操作（找→筛→移动→打开）带规划与回填。
4. **分层记忆 + 偏好学习**：记住常用目录、习惯、历史宏。
5. **形象可插拔升级**：支持 VRM/3D 与多形象切换市场（用户自带）。
6. **模型分级路由（ModelRouter）**：按复杂度在本地通用模型与云端高级 API 间分流，含低置信自动升级、隐私/成本闸、可手动覆盖（见 `model-routing` 规则）。

### Moonshots（探索｜标注风险）

1. **屏幕理解（视觉 Agent）**：截屏 + 多模态理解当前界面，操控任意 GUI（风险：延迟/准确率/隐私）。
2. **主动助手**：基于上下文主动提醒/建议（风险：打扰感、误判）。
3. **工作流录制→自动化**：把一次手动操作录成可复用流程（风险：脆弱性）。
4. **本地小模型 + 设备端 ODR**：隐私优先、离线可用，接 Windows On-device Agent Registry。

## 附录

### 阅读的文件/目录

- 工作区根（仅 `.cursor/`，无源码）
- `.cursor/rules/*.mdc`（确认与本项目不匹配，属 AIGC 平台模板）
- 技能模板：`architecture-advisor/report-template.md`、`oss-reference.md`

### 检索关键词与链接

- desktop pet AI companion Live2D LLM → Open-LLM-VTuber / Kokoro Engine / MeuxCompanion / Warashi
- LLM computer use Windows automation → Windows-MCP(CursorTouch) / Terminator(mediar-ai)
- MCP architecture 2026 → modelcontextprotocol.io（2026-07-28 无状态+扩展化 RC）/ Microsoft Learn ODR

### 决策记录（已确认）

1. ✅ 技术栈：**Tauri 2（Rust 核 + Vue3/TS 前端）**
2. ✅ LLM/语音：**本地优先**（Ollama/llama.cpp + sherpa-onnx/Whisper + Edge TTS），云端可切换
3. ✅ 脚本执行：**纳入 MVP**，置于白名单 + 沙箱 + 强确认 + 审计
4. ✅ 已替换 `.cursor/rules` 为桌面助手约束（project-context / global / agent-workflow / tools-security / rust-core / frontend / storage）
5. ✅ 优先复用开源：系统操控复用 Windows-MCP/Terminator，不自研 UIA

### 待定（次要）

- 形象首选：建议 MVP 先 Live2D 卡通（生态最成熟），VRM/3D 后置——如有偏好可调整。
