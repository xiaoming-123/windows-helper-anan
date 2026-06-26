# 前端页面与后端 API 对照表

排查时先查本表，再用 `grep` 补充细节。

## 路由 → 页面

| 路由 | 页面 | 说明 |
|------|------|------|
| `/login` | `views/Login.vue` | 登录 |
| `/dashboard` | `views/Dashboard.vue` | 工作台 |
| `/works` | `views/workflow/List.vue` | 作品列表 |
| `/works/:id` | `views/workflow/Studio.vue` | 作品制作（三栏编辑器，fullBleed） |
| `/styles` | `views/Styles.vue` | 风格与插件 |
| `/settings` | `views/Settings.vue` | 设置 |
| `/dev/runner` | `views/workflow/Runner.vue` | 开发者工具（仅 DEV） |

**布局**：`layout/index.vue` — 侧栏菜单、面包屑、全局 `TaskDrawer`

**旧路径重定向**：`/workflow/*` → `/works` 或 `/styles`

## 关键子组件（Studio）

| 组件 | 路径 | 职责 |
|------|------|------|
| TaskDrawer | `components/TaskDrawer/` | 全局任务中心抽屉 |
| MarketplacePanel | `views/workflow/components/MarketplacePanel.vue` | 插件市场面板 |

Studio 内分镜/章节/场景编辑见 `views/workflow/Studio.vue` 及其 `components/` 子目录。

## Pinia Store

| Store | 路径 | 职责 |
|-------|------|------|
| user | `store/user.ts` | 登录态、用户信息 |
| taskCenter | `store/taskCenter.ts` | 任务轮询、全局任务列表 |

## 前端 API 模块

| 文件 | 领域 |
|------|------|
| `api/auth.ts` | 登录、登出、当前用户 |
| `api/workflow.ts` | Work、Chapter、Scene、Task、Asset、生图 |
| `api/system.ts` | 菜单、用户、角色 |

HTTP 封装：`utils/request.ts`（Sa-Token `satoken` header、401 跳转）

## 后端 Controller 对照

| Controller | 前缀/领域 | 常见关联页面 |
|------------|-----------|--------------|
| `AuthController` | 认证 | Login |
| `WorkController` | 作品 CRUD | List、Studio |
| `ChapterController` | 章节 | Studio |
| `SceneController` | 分镜 | Studio |
| `TaskController` | 任务状态/提交 | Studio、TaskDrawer |
| `AssetController` | 资源文件 | Studio 预览区 |
| `WorkflowController` | ComfyUI 工作流 | Runner、生图 |
| `WorkflowPluginController` | 插件 | Styles、MarketplacePanel |
| `StyleBibleController` | 风格圣经 | Styles、Studio |
| `SysMenuController` | 侧栏菜单 | layout |
| `SysUserController` / `SysRoleController` | 系统管理 | Settings |

## 排查快捷命令

```bash
# 按中文文案找页面
rg "用户提到的文案" aigc-workflow-web/src

# 按 API 路径找前端调用
rg "/api/works" aigc-workflow-web/src

# 按路径找后端入口
rg "@RequestMapping|@GetMapping|@PostMapping" backend/src/main/java/zhangchaoqun/controller/

# 按 Service 方法找业务逻辑
rg "方法名或业务关键词" backend/src/main/java/zhangchaoqun/service/
```

## 常见故障模式

| 现象 | 优先查 |
|------|--------|
| 401 / 跳转登录 | `request.ts` 拦截器、`localStorage satoken` |
| 按钮无反应 | 组件事件 → API 是否调用 → Network 状态码 |
| 数据不刷新 | Pinia action、`taskCenter` 轮询、Studio 局部 state |
| 生图卡住 | `TaskController`、MQ Consumer、`TaskStatus` 枚举 |
| ID 精度丢失 | 前端是否把 Snowflake 当 number |
| 枚举显示错 | 前后端 status 字符串是否一致 |
