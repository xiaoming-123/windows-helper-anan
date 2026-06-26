---
name: frontend-coding-standards
description: >-
  前端编码规范（Vue 3 + TypeScript 最佳实践）。在编写或修改 Vue/TS 代码、组件、Store、
  API 层时使用。code-audit-fix 第 4、6 步执行修改时须遵循本规范。
disable-model-invocation: true
---

# 前端编码规范

后续前端改动须遵循本规范。审查类检查见 [vue-standards](../vue-standards/SKILL.md)。

## 技术栈约定

- Vue 3 Composition API + `<script setup lang="ts">`
- TypeScript 严格模式，禁止 `any`（第三方类型缺失时用 `unknown` + 类型守卫）
- Pinia 管理跨组件状态；组件内局部状态用 `ref` / `reactive`
- Vue Router 懒加载路由组件

## 目录与文件

```
src/
├── api/          # HTTP 请求，按领域分文件
├── components/   # 可复用组件（PascalCase.vue）
├── composables/  # 可复用逻辑（useXxx.ts）
├── router/
├── stores/       # Pinia store（useXxxStore.ts）
├── types/        # 共享类型定义
└── views/        # 页面级组件
```

- 单文件组件：`PascalCase.vue`
- Composable / Store / 工具：`camelCase.ts`，composable 以 `use` 开头
- 一个文件一个主要导出（组件 / composable / store）

## 组件规范

```vue
<script setup lang="ts">
// 1. import
// 2. props / emits（defineProps / defineEmits + 类型）
// 3. composables / stores
// 4. 响应式状态
// 5. computed
// 6. watch
// 7. 生命周期
// 8. 方法
</script>
```

- Props 必须声明类型，必要时 `withDefaults`
- Emits 必须类型化：`defineEmits<{ submit: [id: string] }>()`
- 模板中复杂表达式提取为 `computed`
- 避免在模板中直接调用方法（除事件处理器外）
- 组件不超过 300 行；超出则拆分或提取 composable

## TypeScript

- 接口 / 类型：`PascalCase`，放 `types/` 或与模块同文件
- API 响应必须定义类型，禁止 `response: any`
- 枚举优先 `as const` 对象或 union type，避免 numeric enum
- 可选链 `?.` 与空值合并 `??`，避免 `||` 误吞 `0` / `''`

## 状态管理（Pinia）

```typescript
export const useUserStore = defineStore('user', () => {
  const user = ref<User | null>(null)
  const isLoggedIn = computed(() => user.value !== null)

  async function fetchUser() { /* ... */ }

  return { user, isLoggedIn, fetchUser }
})
```

- Setup Store 风格（Composition API）
- Store ID 全局唯一、语义清晰
- 异步 action 须处理 loading / error 状态
- 不在 store 中直接操作 DOM 或 Router（通过参数或回调解耦）

## API 层

- 统一 HTTP 客户端（axios/fetch 封装），集中处理 baseURL、拦截器、Token
- 按领域拆分：`api/user.ts`、`api/order.ts`
- 每个 API 函数：明确入参/返回类型，命名 `动词 + 资源`（`fetchUserList`、`createOrder`）
- 错误在拦截器统一处理；业务层只处理业务逻辑错误

```typescript
// api/http.ts — 拦截器示例结构
// request: 注入 Authorization
// response: 解包统一响应体；401 跳转登录
```

## 样式

- 优先 scoped CSS；全局样式放独立文件
- 类名 BEM 或语义化，避免深层嵌套（≤ 3 层）
- 颜色 / 间距使用 CSS 变量或设计 token，禁止魔法数字散落

## 性能

- 大列表用虚拟滚动；图片懒加载
- `v-for` 必须 `:key`（不用 index，除非静态列表）
- 路由与重型组件 `defineAsyncComponent` 懒加载
- 避免不必要的 `watch`；大对象用 `shallowRef`

## 安全

- 禁止 `v-html` 渲染用户输入；必须用时先 sanitize
- 敏感信息不进 localStorage 明文；Token 考虑 httpOnly cookie 方案
- 路由守卫校验权限，不仅依赖 UI 隐藏

## 测试

- 工具函数 / composable 须有单元测试
- 关键交互组件用 Vue Test Utils + Vitest
- E2E 覆盖主流程（登录、核心 CRUD）

## 禁止事项

- ❌ Options API 新代码（遗留代码修改时逐步迁移）
- ❌ `@ts-ignore` / `@ts-nocheck`（须注释理由并限期修复）
- ❌ 直接修改 props
- ❌ 在 computed 中产生副作用
- ❌ console.log 提交到主分支
