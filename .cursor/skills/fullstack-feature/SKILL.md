---
name: fullstack-feature
description: >-
  全栈功能开发子流程：需求澄清 → 表结构与详细设计 → 先后端实现 → 单元测试 → 前后端联调对齐。
  连续执行五阶段并自动写入 docs/features/ 设计文档，无需阶段间用户确认。
  Use when the user asks for a new feature, CRUD module, API + UI, database migration,
  or mentions 全栈开发、表结构设计、前后端联调、/fullstack-feature.
---

# 全栈功能开发子代理

**连续执行**五个阶段，阶段间不暂停等待用户确认；信息严重不足时最多一次性提问，收到回答后继续跑完全流程。

## 进度清单

复制并跟踪（同步勾选写入设计文档顶部 YAML）：

```
- [ ] 1 理解用户需求
- [ ] 2 表结构和详细设计
- [ ] 3 实现先后端代码
- [ ] 4 单元测试
- [ ] 5 前后端联调对齐
```

---

## 设计文档（自动填写）

**禁止**只输出空白模板或「请复制以下结构」。必须**写入磁盘**并随阶段更新。

| 项 | 规则 |
|----|------|
| 路径 | `docs/features/{feature-slug}.md` |
| slug | 英文 kebab-case，如 `scene-batch-export` |
| 结构 | 遵循 [design-template.md](design-template.md) 全部章节 |
| 阶段 1 结束 | 创建文件，填写「需求摘要」 |
| 阶段 2 结束 | 填写「数据设计」「API 设计」「前端设计」「实现计划」「测试计划」 |
| 阶段 3–4 | 实现计划批次打勾；代码路径与文档保持一致 |
| 阶段 5 结束 | 填写「联调对照表」；顶部进度清单全部 `[x]` |

文档顶部可选 frontmatter（便于检索）：

```yaml
---
feature: scene-batch-export
status: done
created: 2026-06-09
---
```

结构/schema 见 [design-template.md](design-template.md)；**内容必须据实填写**，不得留 `[...]` 占位符（除用户尚未提供的可选信息，须标注「待补充：原因」）。

---

## 阶段 1：理解用户需求

**目标**：明确做什么、不做什么、如何验收。

1. 阅读用户描述与相关代码/文档（`docs/`、`.cursor/rules/`、`AGENTS.md`）
2. **创建** `docs/features/{feature-slug}.md`，填写「需求摘要」全节
3. 信息不足时**一次性**列出问题；若用户未在线，按最合理假设推进并在文档「待确认问题」标注假设
4. **立即进入阶段 2**（不等待确认）

---

## 阶段 2：表结构和详细设计

**目标**：可落地的设计，然后写代码。

1. **数据层**（遵循 `.cursor/rules/database.mdc`）：
   - 新表 DDL：`backend/src/main/resources/db/migration/V{n}__*.sql`（Flyway 递增版本）
   - 禁止 DB 外键；关联在 Service 层保证一致性
   - 标准字段：`id`（自增）、`deleted`、`create_time`、`update_time`、`version`
   - 索引：`idx_{表}_{字段}`；状态枚举与项目一致
2. **后端 API 设计**：REST 路径、DTO、分页、`R<T>`
3. **前端设计**：路由、组件、Pinia、API 模块
4. **更新** `docs/features/{feature-slug}.md`：数据/API/前端/实现计划/测试计划各节写满
5. 新表同步更新 `docs/DATABASE_SPEC.md`
6. **立即进入阶段 3**

---

## 阶段 3：实现先后端代码

**顺序**：后端先行，前端对接已定 API 契约。

### 3.1 后端（单次改动尽量 ≤5 文件，超出拆分批次）

| 顺序 | 产物 |
|------|------|
| 1 | Flyway 迁移 SQL |
| 2 | Entity（`@Getter`/`@Setter`/`@Builder`，禁止 `@Data`） |
| 3 | Mapper 接口 + 必要 XML |
| 4 | Request/Response DTO |
| 5 | Service（业务逻辑中文注释） |
| 6 | Controller（统一 `R<T>`，输入 XSS 过滤与长度校验） |

自验证：`mvn compile -f backend/pom.xml`

### 3.2 前端

| 顺序 | 产物 |
|------|------|
| 1 | `src/types/` 类型定义 |
| 2 | `src/api/` API 封装（复用 `@/utils/request`） |
| 3 | Pinia store（如需） |
| 4 | 页面/组件（`<script setup lang="ts">`，禁止 Options API） |

自验证：`cd aigc-workflow-web && npm run type-check`

每完成一批次，回写设计文档「实现计划」对应行 ✅。

**完成后立即进入阶段 4**。

---

## 阶段 4：单元测试

**后端**（必做，覆盖 Service 核心路径）：

- 位置：`backend/src/test/java/zhangchaoqun/`
- 框架：JUnit 5 + Mockito + AssertJ
- 结构：`@Nested` 按方法分组；Mock Mapper/Redis 等依赖
- 覆盖：正常路径、资源不存在、边界参数、状态流转

运行：`mvn test -f backend/pom.xml -Dtest={ClassName}`

**前端**（按需）：纯函数 Vitest；复杂组件才补测。

更新设计文档「测试计划」：已实现用例标 ✅。

**完成后立即进入阶段 5**。

---

## 阶段 5：前后端联调对齐

**契约对齐清单**：

| 检查项 | 说明 |
|--------|------|
| URL / Method | 与前端 `src/api/` 一致 |
| 请求字段名 | camelCase JSON 与 DTO 一致 |
| 响应结构 | `R<T>` 的 `code`/`data`/`msg`；分页字段名一致 |
| ID 类型 | 前端 Snowflake 不丢精度 |
| 枚举值 | status 等与后端常量一致 |
| 错误码 | 401/403/404 前端有统一处理 |

**执行验证**：

1. `mvn compile -f backend/pom.xml`
2. `cd aigc-workflow-web && npm run type-check`
3. **填写**设计文档「联调对照表」每一行（前端函数 ↔ 后端路径 ↔ ✅/❌）
4. 顶部五阶段进度清单全部 `[x]`；frontmatter `status: done`

**交付**（聊天简要总结，细节以 `docs/features/{feature-slug}.md` 为准）：

- 功能 slug 与文档路径
- 主要变更文件列表
- 验证命令结果
- 未完成项或文档中「待补充」项

---

## 项目约束速查

- 长耗时 AI → RabbitMQ / Redis Stream
- 禁止 Lombok `@Data`；禁止 JPA；禁止 DB 外键
- API Key 从环境变量读取
- 详细表规范：`docs/DATABASE_SPEC.md`、`.cursor/rules/database.mdc`
- 前端规范：`.cursor/rules/vue-editor.mdc`

## 附加资源

- 文档章节 schema：[design-template.md](design-template.md)
- Trae 副本：`.trae/skills/fullstack-feature/`（与 Cursor 侧同步）
