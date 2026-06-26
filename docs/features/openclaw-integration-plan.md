---
feature: openclaw-integration
status: implemented-p0-p2-partial-p3
updated: 2026-06-26
openclaw_version: 2026.6.10
gateway: ws://127.0.0.1:18789
agent_id: desktop-helper
---

# OpenClaw 接入计划

## 1. 目标

将项目内 **OpenClaw Gateway** 作为桌宠的**唯一对话与任务执行引擎**：

| 保留在桌宠 | 交给 OpenClaw |
|-----------|---------------|
| 双窗 UI / 形象 / TTS 口型 / 漫游 | Agent 循环、Skills、Shell、MCP |
| 审批弹窗 + SQLite 会话 | Gateway 工具执行与 session |
| Gateway 进程托管 | 多步规划与工具回填 |

**原则：** Gateway WebSocket + RPC；禁止 if-else 意图树；OpenClaw approval 映射 `ConsentDialog`；Gateway 仅 loopback。

---

## 2. 当前实现（2026-06-26）

### 2.1 已落地模块

```
src-tauri/src/openclaw/
  mod.rs           # 模块入口
  config.rs        # openclaw/.env + openclaw.json 路径
  client.rs        # WS connect、agent RPC、流式事件、标签抽取
  supervisor.rs    # Gateway 进程自动拉起 + 健康探测
  approval.rs      # exec/plugin approval → ConsentDialog → resolve

src-tauri/src/agent/mod.rs      # ANAN_PERSONA、send_message、send_interaction
src-tauri/src/memory/mod.rs     # SQLite 会话 + audit_log 表
src-tauri/src/tts/mod.rs        # Edge TTS
src/components/ConsentDialog.vue
src/components/GatewayStatusBar.vue
src/stores/agent.ts             # 跨窗 agent 状态 + 全局事件
```

### 2.2 能力对照

| 能力 | 状态 | 实现要点 |
|------|------|----------|
| WS 连接 + agent run | ✅ | `OpenClawClient::run_agent` |
| 流式 UI | ✅ | Gateway 事件 → `agent://stream` |
| Gateway 生命周期 | ✅ | `OpenClawSupervisor` 启动时 `ensure_running` |
| 状态指示 | ✅ | `gateway://status` + `GatewayStatusBar` |
| 会话持久化 | ✅ | 完成后 `memory.append_exchange` |
| 情感/动作标签 | ✅ | `extract_embedded_tags` → `avatar://*` |
| 工具审批 | ✅ | `ApprovalCoordinator` + `respond_openclaw_approval` |
| 审计 UI | ⏳ | DB 有表，无前端列表页 |
| 对话/任务双模式 Router | ⏳ | 全部走 OpenClaw，无直连 LLM 分支 |
| `delegate_task` tool | ⏳ | 未暴露给 ChatAgent |
| Task 列表 UI | ⏳ | 未做 |
| MCP 挂载 | ⏳ | P4 |

### 2.3 已注册的 Tauri Commands

| Command | 说明 |
|---------|------|
| `send_message` | 主对话入口 |
| `send_interaction` | 分区触碰 |
| `get_gateway_status` | 当前 phase |
| `restart_gateway` | 重新 ensure_running |
| `get_chat_history` | SQLite 历史 |
| `set_thinking_mode` | 思考流开关 |
| `synthesize_tts` | Edge TTS |
| `respond_openclaw_approval` | 审批回传 |

> 原计划中的 `openclaw_health` / `send_task` 已合并进上述命令，未单独暴露。

---

## 3. 运行时架构（已实现）

```mermaid
flowchart TB
  User[用户] --> Mascot[MascotView / ChatView]
  Mascot --> Cmd[Tauri Commands]

  subgraph Core[Rust 核]
    Agent[agent/mod.rs<br/>ANAN_PERSONA]
    OcClient[openclaw/client.rs]
    Sup[openclaw/supervisor.rs]
    Appr[openclaw/approval.rs]
    Mem[memory SQLite]
    Tts[tts Edge]
  end

  Cmd --> Agent --> OcClient
  Sup --> GW[OpenClaw Gateway<br/>127.0.0.1:18789]
  OcClient --> GW
  GW --> Skills[Skills + 未来 MCP]

  OcClient -->|agent://stream| Mascot
  OcClient -->|avatar://*| Mascot
  Appr -->|tool://consent| Mascot
  Agent --> Mem
  Appr --> Mem
  Cmd --> Tts
```

### 3.1 Session 策略（当前）

- 固定 agent：`desktop-helper`（见 `openclaw.json`）
- 会话上下文：OpenClaw Gateway session + 桌宠侧 SQLite 摘要（user/assistant 交换）

### 3.2 事件映射（已实现）

| Gateway / Rust | 前端事件 | 载荷 |
|----------------|----------|------|
| assistant 文本 delta | `agent://stream` | `content_delta` |
| thinking delta | `agent://stream` | `thinking_delta` |
| 完成 | `agent://stream` | `done: true` |
| 错误 | `agent://stream` | `error` |
| 情感标签 | `avatar://expression` | `{ sequence }` |
| 动作标签 | `avatar://action` | `{ actions }` |
| phase 变化 | `gateway://status` | `GatewayStatusPayload` |
| exec/plugin approval | `tool://consent` | `ConsentRequestPayload` |

---

## 4. 分阶段实施（进度）

### P0 — 连通性 ✅

- [x] `config.rs` / `client.rs` connect + agent RPC
- [x] Gateway 可达性探测（supervisor）
- [x] 端到端 agent 回复

### P1 — 流式对话 ✅

- [x] 流式事件 → `agent://stream`
- [x] ChatPanel 流式光标 + 思考区
- [x] SQLite 写入
- [x] `desktop-helper` agent 配置
- [ ] 独立「任务模式」UI 切换（**未做**，统一单入口）

### P2 — 权限 ⏳ 部分

- [x] `approval.rs` + `ConsentDialog`
- [x] `respond_openclaw_approval`
- [x] audit_log 表写入（approval 路径）
- [ ] 审计前端页
- [ ] `delegate_task` LLM tool

### P3 — 生命周期 🔶 部分

- [x] 启动时 supervisor 自动拉起 Gateway
- [x] GatewayStatusBar + restart
- [x] 系统托盘
- [ ] Task 列表 UI
- [ ] 设置页 Gateway 配置

### P4 — MCP 收敛 ⏳

- [ ] OpenClaw 挂载 Windows-MCP
- [ ] 向量记忆对齐

---

## 5. 前端文件索引

| 文件 | 职责 |
|------|------|
| `stores/agent.ts` | init、send、greet、interact、跨窗 turn/TTS |
| `composables/useAgentStream.ts` | 监听 `agent://stream` |
| `composables/useGatewayStatus.ts` | 监听 `gateway://status` |
| `composables/useAvatarEvents.ts` | 监听 `avatar://expression` |
| `composables/useAvatarActions.ts` | 监听 `avatar://action` |
| `components/ChatPanel.vue` | 气泡 + 输入框 |
| `components/ConsentDialog.vue` | OpenClaw 审批 |
| `components/GatewayStatusBar.vue` | 非 ready 时状态条 |

---

## 6. 配置

### `openclaw/openclaw.json`

- agent `desktop-helper`，模型指向局域网 llama.cpp
- 工作区 `./openclaw/workspace`

### 环境变量

| 变量 | 用途 |
|------|------|
| `OPENCLAW_GATEWAY_TOKEN` | WS 认证（`openclaw/.env`） |
| `OPENCLAW_STATE_DIR` / `OPENCLAW_CONFIG_PATH` | 由 `scripts/openclaw-env.ps1` 设置 |
| `LOCAL_LLM_*` | Gateway 内模型 endpoint |

---

## 7. 安全（仍有效）

| 风险 | 缓解 |
|------|------|
| Token 泄露 | 仅 `.env`，不进前端 |
| 绕过桌宠审批 | approval 必经 `ConsentDialog` |
| WS 暴露 | 仅 127.0.0.1 |
| RCE | OpenClaw tools.profile + 用户确认 |

---

## 8. 后续优先项

1. 审计 UI（读 `audit_log`）
2. OpenClaw MCP 挂载 Windows-MCP / Terminator
3. （可选）任务模式 / Task 列表，或保持单入口简化 UX
4. ASR 唤醒与 barge-in

---

## 9. 参考

- 项目根 [`README.md`](../../README.md)
- 桌宠设计 [`docs/reviews/anan-desktop-pet/`](../reviews/anan-desktop-pet/README.md)
- [OpenClaw Gateway protocol](https://docs.openclaw.ai/gateway/protocol)
