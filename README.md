# Windows 桌面 AI 助手 / 桌宠「安安」

常驻 Windows 桌面的 AI 助手：默认 **AnanRenderer** 自绘 iRobot 风蒸汽机器人 + **OpenClaw Gateway** 流式对话 + **Edge TTS** 口型 + 工具执行审批。

核心心智模型：**LLM 大脑 + OpenClaw/MCP 工具手脚 的 Agent 循环**；危险操作经 **ConsentDialog** 确认，会话写入 **SQLite**。

> 桌宠专项设计：[`docs/reviews/anan-desktop-pet/`](docs/reviews/anan-desktop-pet/README.md)  
> 整体架构评审：[`docs/reviews/2026-06-windows-desktop-assistant-architecture.md`](docs/reviews/2026-06-windows-desktop-assistant-architecture.md)  
> OpenClaw 接入：[`docs/features/openclaw-integration-plan.md`](docs/features/openclaw-integration-plan.md)

## 技术栈

| 层 | 技术 |
|----|------|
| 桌面框架 | Tauri 2（双透明窗 + 系统托盘） |
| 核心 | Rust（OpenClaw 客户端 / Gateway 托管 / TTS / SQLite 记忆 / 审批桥接） |
| 前端 | Vue 3 + TypeScript + Pinia + Vite |
| 对话引擎 | OpenClaw Gateway `ws://127.0.0.1:18789`，agent `desktop-helper` |
| LLM | 局域网 **llama.cpp** OpenAI 兼容 API（`http://192.168.0.72:8080/v1`） |
| TTS | `msedge-tts`（Rust 合成 mp3 → 前端 WebAudio 驱动口型） |

## 目录结构

```
src/                          # Vue3 前端
  avatar/                     #   AvatarRenderer 接口 + AnanRenderer 默认实现
  views/                      #   MascotView（桌宠）/ ChatView（气泡）
  components/                 #   ChatPanel / ConsentDialog / GatewayStatusBar
  composables/                #   漫游、TTS、窗口同步、事件监听、后端桥接
  stores/                     #   agent（跨窗 Pinia + 全局事件）
src-tauri/src/                # Rust 核
  agent/                      #   安安 Persona、send_message / send_interaction
  openclaw/                   #   WS 客户端、Gateway 托管、审批桥接、标签抽取
  memory/                     #   SQLite 会话历史 + audit_log 表
  security/                   #   权限网关（审批风险分级）
  tts/                        #   Edge TTS 合成
  commands/                   #   Tauri command 注册
docs/                         # 设计与评审
openclaw/                     # OpenClaw Gateway（npm devDependency）
  openclaw.json               # Gateway / agent / 模型配置
  workspace/                  # Agent 工作区（AGENTS.md、SOUL.md 等）
  state/                      # 运行时状态（gitignore）
public/                       # favicon.svg
src-tauri/icons/              # 应用图标（源图 icon.png）
scripts/                      # openclaw-env.ps1、crop-icon-square.ps1 等
```

## 运行

```bash
npm install
npm run type-check     # 前端类型检查
npm run tauri dev      # 启动桌宠（Rust 首次编译较慢）
```

Tauri 启动时会**自动尝试拉起 OpenClaw Gateway**（`OpenClawSupervisor`）。若失败，对话气泡内 `GatewayStatusBar` 显示状态并支持手动重启。

可选手动运维：

```powershell
npm run openclaw:gateway    # 单独启动 Gateway
npm run openclaw:status     # 检查状态
npm run openclaw:agent -- "你好"
```

## 已实现功能

### 桌宠与 UI

| 能力 | 说明 |
|------|------|
| 双窗 | `mascot` 180×222 透明置顶 + `chat` 300×300 气泡跟随（`windowSync.ts`） |
| 形象 | `AnanRenderer` Canvas 2D：白/银壳、黑面屏、青蓝 LED 眼/嘴、手脚动画 |
| 交互 | 拖拽；单击分区互动；双击开合对话；托盘：漫游/对话/回原位/退出 |
| 漫游 | `useRoam` 当前显示器工作区内 2D 随机走动，对话展开时自动暂停 |
| 口型 | 回复结束 → Edge TTS → `lipSync(0..1)` 驱动 LED 嘴型 |

### 对话与 Agent

| 能力 | 说明 |
|------|------|
| 流式对话 | OpenClaw `agent` RPC → `agent://stream`（content/thinking delta） |
| 情感标签 | LLM 内联 `[happy]` 等 → `avatar://expression` → `setExpression` |
| 动作标签 | `[action:wave|walk_on|sit|…]` → `avatar://action` → 转身/漫游/动作 |
| 分区互动 | `hitRegion` + `send_interaction(region, tap)` → 安安口吻回应 |
| 会话记忆 | SQLite `memory.sqlite`（app data dir），`get_chat_history` 恢复末条回复 |
| 工具审批 | OpenClaw `exec.approval` → `tool://consent` → `ConsentDialog` |

### Tauri Commands

| Command | 作用 |
|---------|------|
| `send_message` | 用户文本 → OpenClaw agent |
| `send_interaction` | 分区触碰 → 组装 prompt → agent |
| `get_gateway_status` / `restart_gateway` | Gateway 状态与重启 |
| `get_chat_history` | 最近 50 条消息 |
| `set_thinking_mode` | 是否展示思考流 |
| `synthesize_tts` | Edge TTS 合成 mp3 字节 |
| `respond_openclaw_approval` | 用户确认/拒绝工具执行 |

### 跨窗全局事件

| 事件 | 用途 |
|------|------|
| `agent://stream` | 流式文本/思考/完成/错误 |
| `ui://turn` | 回合 begin/end（busy、清空、TTS 触发） |
| `avatar://expression` | 情感标签序列 |
| `avatar://action` | 动作标签列表 |
| `tts://speak` / `tts://stop` | TTS 播放控制 |
| `gateway://status` | Gateway 阶段变化 |
| `tool://consent` | OpenClaw 审批弹窗 |
| `tray://roam-toggle` 等 | 托盘菜单 |
| `chat://placement` / `chat://shown` | 气泡朝向与聚焦 |

## 环境准备

### 本机工具链（示例路径 `D:\soft`）

```powershell
. D:\soft\windows-helper-env.ps1
rustc --version
```

### LLM

确保 `http://192.168.0.72:8080/v1` 可达。可覆盖：

- `LOCAL_LLM_ENDPOINT` / `LOCAL_LLM_MODEL` / `LOCAL_LLM_API_KEY`

### OpenClaw 首次配置

```powershell
npm install
Copy-Item openclaw\.env.example openclaw\.env   # token 见 openclaw.json
```

## 图标

源图：`src-tauri/icons/icon.png`。重新生成各平台图标：

```bash
npm run tauri icon src-tauri/icons/icon.png
```

## 待接入

- Live2D 适配器（用户自带模型）
- 分区互动：`long_press` / `stroke` 手势、InteractionRule 配置表
- 漫游：Fall 下落、跨显示器、RoamConfig 持久化
- 唤醒词 + 流式 ASR + barge-in
- 向量长期记忆、审计 UI
- Windows-MCP / Terminator 经 OpenClaw MCP 挂载
