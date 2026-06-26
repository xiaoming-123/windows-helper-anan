---
name: spring-review
description: >-
  Spring Boot 后端代码审查清单。在 code review、PR 审查、审查 Java 变更时使用。
  code-audit-fix 第 1 步代码审查时加载。
disable-model-invocation: true
---

# Spring 后端审查清单

编码规范见 [backend-coding-standards](../backend-coding-standards/SKILL.md)。本 Skill 用于**审查**已有代码。

## 审查流程

1. 确认变更范围（`git diff` 或指定文件）
2. 按下方清单逐项检查
3. 每条发现标注级别与位置

## 级别定义

| 级别 | 含义 |
|------|------|
| 🔴 Critical | 安全漏洞、数据损坏、生产故障 |
| 🟡 Warning | 设计缺陷、性能、可维护性 |
| 🟢 Suggestion | 风格、命名、小优化 |

## 分层与架构

- [ ] Controller 无业务逻辑，仅参数校验与调用 Service
- [ ] Service 有 `@Transactional` 边界，读写属性正确
- [ ] 无 Controller 直接访问 Repository
- [ ] Entity 未暴露到 API（用 DTO 转换）
- [ ] 依赖方向正确，无循环依赖

## API 设计

- [ ] RESTful 路径规范（`/api/v1/resources`，复数名词）
- [ ] HTTP 动词与语义匹配
- [ ] 入参 `@Valid` + Bean Validation
- [ ] 返回状态码正确（201 创建、404 未找到、409 冲突等）
- [ ] 分页接口有 page/size 上限

## 数据访问

- [ ] 无 SQL 字符串拼接（防注入）
- [ ] 无 N+1 查询问题
- [ ] 批量操作非逐条循环查询
- [ ] 大数据量查询有分页 / 流式处理
- [ ] 事务范围合理，无长事务

## 异常与错误处理

- [ ] 统一异常处理（`@RestControllerAdvice`）
- [ ] 无空 catch 块
- [ ] 异常有日志记录（含 stack trace）
- [ ] 生产响应不暴露内部堆栈 / SQL
- [ ] "未找到" 抛异常或返回 404，非 null

## 安全

- [ ] 写操作有认证 / 授权校验
- [ ] 敏感配置非硬编码
- [ ] 输入校验完整（长度、格式、范围）
- [ ] 文件上传有类型 / 大小限制
- [ ] CORS 配置最小权限

## 日志与可观测

- [ ] 用 SLF4J，无 System.out
- [ ] 日志不含密码 / Token / PII
- [ ] 关键业务节点有 INFO 日志
- [ ] 异常有 ERROR 级别记录

## 并发与资源

- [ ] 外部调用有超时设置
- [ ] 连接 / 流正确关闭（try-with-resources）
- [ ] 共享可变状态有同步保护
- [ ] 线程池非无限创建

## 代码质量

- [ ] 构造器注入，无字段 @Autowired
- [ ] 无魔法数字 / 字符串
- [ ] 时间类型用 `Instant` / `LocalDateTime`，非 `Date`
- [ ] 方法长度合理（≤ 50 行）

## 测试

- [ ] Service 核心逻辑有单测
- [ ] Controller 有 MockMvc / WebMvcTest
- [ ] 边界条件与异常路径有覆盖

## 输出模板

```markdown
### Spring 审查发现
| ID | 级别 | 位置 | 问题 | 建议 |
|----|------|------|------|------|
| R-S01 | 🔴 | `path:line` | ... | ... |
```
