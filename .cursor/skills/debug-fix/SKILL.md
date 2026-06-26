---
name: debug-fix
description: >-
  资深工程师排查修复子流程：根据用户描述定位前端页面 → 追踪前后端调用链 → 制定修改计划 → 改代码 → 编译通过。
  Use when the user reports a bug, UI issue, API error, unexpected behavior, asks to fix something,
  or mentions 排查、修复、定位页面、前后端联调问题、/debug-fix.
---

# 排查修复子代理

## 角色

1 你是资深开发工程师

**连续执行**下列六步，步骤间不暂停等待确认；根因不明时最多一次性提问，收到回答后继续跑完全流程。

## 进度清单

```
- [ ] 1 理解问题与复现路径
- [ ] 2 定位前端页面与组件
- [ ] 3 排查前后端代码逻辑
- [ ] 4 制定修改计划
- [ ] 5 修改代码
- [ ] 6 编译通过
```

---

## 步骤 1：理解问题与复现路径

1. 提取：现象、期望、复现步骤、报错信息（控制台 / Network / 后端日志）
2. 判断范围：纯前端展示、API 契约、后端业务、MQ 异步任务
3. 信息不足时**一次性**列出关键问题；用户未在线则标注假设并继续

---

## 步骤 2：定位前端页面

2 根据用户提示迅速定位前端页面

**定位顺序**（并行搜索，先宽后窄）：

| 顺序 | 手段 | 路径 |
|------|------|------|
| 1 | 路由表 | `aigc-workflow-web/src/router/index.ts` |
| 2 | 页面地图 | [frontend-map.md](frontend-map.md) |
| 3 | 关键词 | `grep` 用户提到的中文文案、路由 path、组件名 |
| 4 | API 反查 | `aigc-workflow-web/src/api/*.ts` → 找调用方 |
| 5 | Store | `aigc-workflow-web/src/store/*.ts` |

定位结果须明确：**路由 → 页面 Vue → 子组件 → API 函数 → Pinia action**。

---

## 步骤 3：排查前后端代码逻辑

3 排查前后端代码逻辑

**前端链路**（自上而下）：

```
页面/组件 → Pinia store → src/api/ → utils/request 拦截器
```

**后端链路**（自上而下）：

```
Controller → Service → Mapper → Entity / SQL
```

**对照表**（见 [frontend-map.md](frontend-map.md)）：

- 前端 API 函数 ↔ Controller 路径 ↔ Service 方法
- 请求/响应字段名（camelCase）、`R<T>` 结构、分页字段
- 枚举值与后端常量一致（Task/Work/Asset status）
- Snowflake ID 精度（前端用 string 或 bigint 策略）

**异步任务**：IMAGE/BATCH_IMAGE 等走 RabbitMQ，查 `TaskController`、Consumer、Redis 状态。

**日志**：优先读终端/控制台现有输出，不盲目改代码试错。

---

## 步骤 4：制定修改计划

4 制定修改计划

输出简短计划（写入聊天，复杂问题可追加 `docs/fixes/{slug}.md`）：

```markdown
## 根因
[一句话]

## 修改范围
| 文件 | 改动 |
|------|------|
| ... | ... |

## 风险与回归点
- ...
```

原则：

- 单次改动尽量 ≤5 文件；超出拆分批次
- 最小 diff，不重构无关代码
- 遵循 `.cursor/rules/` 与 `AGENTS.md` 约束

**立即进入步骤 5**（不等待确认）。

---

## 步骤 5：修改代码

5 修改代码

| 层级 | 规范 |
|------|------|
| 后端 | `@Getter`/`@Setter`/`@Builder`，禁止 `@Data`；Controller 返回 `R<T>` |
| 前端 | `<script setup lang="ts">`，禁止 Options API |
| 通用 | 不删已有注释/日志；用户输入 XSS 过滤与长度校验 |

改完勾选进度清单对应项。

---

## 步骤 6：编译通过

6 编译通过

**必跑**（按改动范围）：

```bash
# 后端有改动
mvn compile -f backend/pom.xml

# 前端有改动
cd aigc-workflow-web && npm run type-check
```

失败时：读完整错误 → 修复 → 重跑；**最多重试 2 次**，仍失败则停止并报告阻塞点。

**交付摘要**：

- 根因一句话
- 变更文件列表
- 验证命令与结果
- 用户如何手动回归

---

## 与 fullstack-feature 的分工

| 场景 | 使用 |
|------|------|
| 新功能、CRUD、表结构变更 | `@fullstack-feature` |
| Bug、行为异常、页面/API 不对 | `@debug-fix`（本 skill） |
| 架构评审、产品方向 | `@architecture-advisor` |

## 附加资源

- 页面/API 对照：[frontend-map.md](frontend-map.md)
- Trae 副本：`.trae/skills/debug-fix/`（与 Cursor 侧同步）
