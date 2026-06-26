# TOOLS.md - 桌宠环境备忘

本文件记录**与本机/OpenClaw 相关**的环境信息，Skills 文档不含这些细节。

## 桌宠应用

| 项 | 值 |
|---|---|
| 应用 | Windows 桌宠「安安」（Tauri 2） |
| Gateway | `ws://127.0.0.1:18789` |
| Agent ID | `desktop-helper` |
| 工作区 | `./openclaw/workspace` |
| 状态目录 | `./openclaw/state`（gitignore） |
| LLM | 局域网 llama.cpp `http://192.168.0.72:8080/v1` |
| 默认模型 | `Qwen3.5-9B-Q8_0.gguf` |

## 启动命令

```powershell
npm run tauri dev          # 桌宠（会自动尝试拉起 Gateway）
npm run openclaw:gateway     # 单独启动 Gateway
npm run openclaw:status
```

## TTS

- 引擎：Edge TTS（Rust `msedge-tts`）
- 口型：前端 WebAudio 幅度 → `lipSync`
- 朗读前会剥离 `[tag]` 与 emoji

## 待配置（按需填写）

```markdown
### 常用目录
- 桌面 → C:\Users\...\Desktop

### 常用程序
- （在此记录别名与路径）

### MCP（P4 计划）
- Windows-MCP / Terminator 挂载后在此记 endpoint
```

## 相关文档

- 项目 [`README.md`](../../README.md)
- OpenClaw 接入 [`docs/features/openclaw-integration-plan.md`](../../docs/features/openclaw-integration-plan.md)
