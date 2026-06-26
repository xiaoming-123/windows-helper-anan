# 开源对标索引（AIGC / 工作流 / 内容生产）

按需选取 2–4 项深读，结合 `WebSearch` / `WebFetch` / `gh` 获取最新 README 与目录结构。

## AIGC 流水线与多模态

| 领域 | 参考仓库 | 可借鉴点 |
|------|----------|----------|
| 节点式生图 | [ComfyUI](https://github.com/comfyanonymous/ComfyUI) | 工作流 JSON、队列、进度回调 |
| SD WebUI | [stable-diffusion-webui](https://github.com/AUTOMATIC1111/stable-diffusion-webui) | 扩展插件、脚本批处理 |
| 视频/图工作流 | [InvokeAI](https://github.com/invoke-ai/InvokeAI) | 资产管理、会话式 UI |
| LLM 编排 | [LangGraph](https://github.com/langchain-ai/langgraph) | 有状态 Agent 图、检查点 |
| LLM 应用框架 | [dify](https://github.com/langgenius/dify) | 工作流 DSL、RAG、多租户 |
| 低代码 AI 流 | [Flowise](https://github.com/FlowiseAI/Flowise) | 可视化链、API 暴露 |

## 任务队列与异步

| 领域 | 参考仓库 | 可借鉴点 |
|------|----------|----------|
| 分布式任务 | [Temporal](https://github.com/temporalio/temporal) | 长流程 Saga、重试策略 |
| Celery 生态 | [celery/celery](https://github.com/celery/celery) | 任务状态、结果后端 |
| 轻量队列 UI | [bull-board](https://github.com/felixmosh/bull-board) | 任务看板、失败重跑 |

## 内容创作 / 小说 / 章节

| 领域 | 参考仓库 | 可借鉴点 |
|------|----------|----------|
| 写作工具 | [novelWriter](https://github.com/vkbo/novelWriter) | 章节结构、元数据 |
| 剧本/场景 | 检索 `screenplay editor open source` | 场景切分、角色表 |
| 字幕/时间轴 | [subtitle-editor](https://github.com/np1m/subtitle-editor) 等 | 时间轴编辑、导出 |

## 企业级后端参考（Java）

| 领域 | 参考仓库 | 可借鉴点 |
|------|----------|----------|
| 模块化单体 | [ruoyi-vue-pro](https://github.com/YunaiV/ruoyi-vue-pro) | 权限、多租户、代码生成 |
| 微服务示例 | [pig](https://github.com/pig-mesh/pig) | 网关、OAuth、任务调度 |
| 对象存储集成 | MinIO 官方 examples | 预签名 URL、分片上传 |

## 前端 / 编辑器

| 领域 | 参考仓库 | 可借鉴点 |
|------|----------|----------|
| 富文本 | [tiptap](https://github.com/ueberdosis/tiptap) | 扩展、协同 |
| 看板 | [vue-kanban](https://github.com/BrockReece/vue-kanban) 或自研 Task 看板 | 拖拽、状态列 |
| 工作流画布 | [LogicFlow](https://github.com/didi/LogicFlow) | 节点编排 UI |

## 检索技巧

```bash
# GitHub CLI（若可用）
gh search repos "comfyui workflow manager" --sort stars --limit 10
gh repo view owner/repo --json description,stargazerCount,url

# 关键词组合
# aigc workflow platform / novel to video / llm scene split / comfyui queue api
```

## 对标输出 checklist

- [ ] README 中的架构说明 / docs 目录
- [ ] 核心 domain 模型（实体与状态）
- [ ] API 或 SDK 边界设计
- [ ] 任务失败与重试策略
- [ ] 最近 6 个月 commit / release 活跃度
