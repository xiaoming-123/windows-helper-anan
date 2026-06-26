---
name: backend-coding-standards
description: >-
  后端编码规范（Java + Spring Boot 最佳实践）。在编写或修改 Controller、Service、
  Repository、配置类时使用。code-audit-fix 第 4、6 步执行修改时须遵循本规范。
disable-model-invocation: true
---

# 后端编码规范

后续后端改动须遵循本规范。审查类检查见 [spring-review](../spring-review/SKILL.md)。

## 分层架构

```
controller/   → 接收请求、参数校验、返回响应（不含业务逻辑）
service/      → 业务逻辑、事务边界
repository/   → 数据访问（JPA / MyBatis / JdbcTemplate）
domain/       → 实体、值对象、领域事件
dto/          → 请求/响应传输对象
config/       → Spring 配置、Filter、Interceptor
```

- 依赖方向：Controller → Service → Repository，禁止反向依赖
- Controller 不直接访问 Repository
- 跨层数据用 DTO 传输，Entity 不暴露到 API 层

## 命名约定

| 类型 | 规范 | 示例 |
|------|------|------|
| Controller | `XxxController` | `UserController` |
| Service 接口 | `XxxService` | `UserService` |
| Service 实现 | `XxxServiceImpl` | `UserServiceImpl` |
| Repository | `XxxRepository` / `XxxMapper` | `UserRepository` |
| DTO 请求 | `XxxRequest` / `CreateXxxRequest` | `CreateUserRequest` |
| DTO 响应 | `XxxResponse` / `XxxDto` | `UserResponse` |
| 异常 | `XxxException` | `ResourceNotFoundException` |

- 方法名：动词开头（`findById`、`createUser`、`deleteOrder`）
- 常量：`UPPER_SNAKE_CASE`
- 包名全小写，不用复数（`service` 非 `services`）

## Controller 规范

```java
@RestController
@RequestMapping("/api/v1/users")
@RequiredArgsConstructor
public class UserController {

    private final UserService userService;

    @GetMapping("/{id}")
    public ResponseEntity<UserResponse> getUser(@PathVariable Long id) {
        return ResponseEntity.ok(userService.findById(id));
    }

    @PostMapping
    public ResponseEntity<UserResponse> createUser(
            @Valid @RequestBody CreateUserRequest request) {
        return ResponseEntity.status(HttpStatus.CREATED)
                .body(userService.create(request));
    }
}
```

- RESTful 路径：`/api/v1/{resource}`，复数名词，小写 kebab-case
- HTTP 动词语义正确：GET 查询、POST 创建、PUT 全量更新、PATCH 部分更新、DELETE 删除
- 入参 `@Valid` + Bean Validation（`@NotNull`、`@Size`、`@Email`）
- 返回统一响应包装（若项目有约定）或 `ResponseEntity<T>`
- Controller 方法 ≤ 10 行，复杂逻辑下沉 Service

## Service 规范

- 业务逻辑集中在 Service；`@Transactional` 标注在 Service 层
- 只读操作：`@Transactional(readOnly = true)`
- 禁止在事务中做远程调用 / 长 I/O（必要时拆分事务）
- 抛出业务异常，不返回 null 表示"未找到"（用 Optional 或抛 `NotFoundException`）

## 数据访问

- 禁止拼接 SQL 字符串；用参数化查询 / JPA / MyBatis `#{}`
- 批量操作避免 N+1（`JOIN FETCH` / `@EntityGraph` / 批量查询）
- 分页必须带 limit；禁止无界 `SELECT *`
- 数据库字段映射明确，禁止 `SELECT *` 在生产代码中

## 异常与错误响应

```java
// 统一异常处理
@RestControllerAdvice
public class GlobalExceptionHandler {

    @ExceptionHandler(ResourceNotFoundException.class)
    public ResponseEntity<ErrorResponse> handleNotFound(ResourceNotFoundException ex) {
        return ResponseEntity.status(HttpStatus.NOT_FOUND)
                .body(new ErrorResponse("NOT_FOUND", ex.getMessage()));
    }
}
```

- 自定义业务异常继承统一基类
- 不吞异常；不 `catch (Exception e) {}`
- 错误响应含：错误码、用户可读消息；生产环境不暴露堆栈
- 日志记录完整异常链：`log.error("...", e)`

## 日志

- SLF4J + Logback，不用 `System.out.println`
- 级别：ERROR 需介入、WARN 异常但可恢复、INFO 关键业务节点、DEBUG 开发调试
- 不记录密码、Token、完整信用卡号等敏感信息
- 结构化日志优先（key-value）

## 配置与安全

- 敏感配置走环境变量 / 配置中心，禁止硬编码密钥
- `@ConfigurationProperties` 类型安全配置
- Profile 分离：`application-dev.yml` / `application-prod.yml`
- 生产默认关闭 debug 端点与 Swagger（或加认证）

## 依赖注入

- 构造器注入优先（`@RequiredArgsConstructor`），禁止字段 `@Autowired`
- 面向接口编程；Service 依赖 Repository 接口

## 测试

- Service 层单元测试（Mockito mock 依赖）
- Controller 层 `@WebMvcTest` 或 MockMvc 集成测试
- Repository 层 `@DataJpaTest` 或 Testcontainers
- 测试方法命名：`shouldXxxWhenYyy` 或 `givenXxx_whenYyy_thenZzz`

## 禁止事项

- ❌ 在 Controller 写 SQL 或业务逻辑
- ❌ 使用 `Date`，用 `Instant` / `LocalDateTime`
- ❌ 捕获异常后不处理或不记录
- ❌ 魔法数字 / 字符串（提取常量或枚举）
- ❌ 同步阻塞调用外部服务无超时设置
