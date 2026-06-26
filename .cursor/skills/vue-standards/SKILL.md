---
name: vue-standards
description: >-
  Vue 3 前端代码审查清单。在 code review、PR 审查、审查 Vue/TS 变更时使用。
  code-audit-fix 第 1 步代码审查时加载。
disable-model-invocation: true
---

# Vue 前端审查清单

编码规范见 [frontend-coding-standards](../frontend-coding-standards/SKILL.md)。本 Skill 用于**审查**已有代码。

## 审查流程

1. 确认变更范围（`git diff` 或指定文件）
2. 按下方清单逐项检查
3. 每条发现标注级别与位置

## 级别定义

| 级别 | 含义 |
|------|------|
| 🔴 Critical | 功能错误、安全漏洞、数据丢失风险 |
| 🟡 Warning | 可维护性、性能、潜在 bug |
| 🟢 Suggestion | 风格、可读性改进 |

## 组件与结构

- [ ] 使用 `<script setup lang="ts">`，无 Options API 新代码
- [ ] 单文件职责清晰，超 300 行已拆分
- [ ] Props / Emits 有完整类型声明
- [ ] 无直接修改 props
- [ ] 目录放置正确（views vs components vs composables）

## TypeScript

- [ ] 无 `any`（除有注释说明的例外）
- [ ] API 响应/请求有类型定义
- [ ] 无 `@ts-ignore` / `@ts-nocheck`（或已标注 TODO）
- [ ] 空值处理用 `?.` / `??`，非滥用 `||`

## 状态与数据流

- [ ] 跨组件状态用 Pinia，非 prop drilling 过深（> 3 层）
- [ ] Store action 有 loading / error 处理
- [ ] 无在 computed 中产生副作用
- [ ] 组件卸载时清理定时器 / 订阅（`onUnmounted`）

## 模板与渲染

- [ ] `v-for` 有稳定 `:key`（非 index，除非静态列表）
- [ ] 模板无复杂内联逻辑（已提取 computed）
- [ ] 条件渲染合理（`v-if` vs `v-show`）
- [ ] 无 `v-html` 渲染不可信内容

## API 与网络

- [ ] 走统一 HTTP 客户端，非散落 raw fetch
- [ ] 错误有用户可感知反馈（toast / message）
- [ ] 无重复请求（防抖 / 取消过期请求）
- [ ] 敏感 Token 非明文存 localStorage（若适用）

## 路由与权限

- [ ] 新路由已注册且懒加载
- [ ] 需鉴权路由有 `beforeEnter` / 全局守卫
- [ ] 404 / 403 有对应页面或重定向

## 性能

- [ ] 大列表有分页或虚拟滚动
- [ ] 重型组件已懒加载
- [ ] 无不必要的 deep watch
- [ ] 图片有 lazy loading（若适用）

## 样式

- [ ] 使用 scoped 或 CSS Modules
- [ ] 无 !important 滥用
- [ ] 响应式布局合理

## 测试

- [ ] 核心 composable / 工具函数有单测
- [ ] 关键交互有测试覆盖（新增功能）

## 输出模板

```markdown
### Vue 审查发现
| ID | 级别 | 位置 | 问题 | 建议 |
|----|------|------|------|------|
| R-V01 | 🔴 | `path:line` | ... | ... |
```
