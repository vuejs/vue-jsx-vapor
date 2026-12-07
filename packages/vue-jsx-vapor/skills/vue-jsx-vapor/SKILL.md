---
name: vue-jsx-vapor
description: Vue JSX that compiles to Vapor Mode by default, the predecessor of vue-jsx. Use when a project depends on vue-jsx-vapor, when JSX renders once and never updates, or when migrating to vue-jsx.
---

# vue-jsx-vapor

Vapor-default entry point of the vue-jsx compiler — same Rust/Oxc compiler, same
JSX syntax, different defaults. Docs: https://vuejsx.dev

## Setup

```bash
pnpm add vue-jsx-vapor
pnpm add vue@3.6.0-rc.18   # Vapor needs Vue 3.6+
```

```ts
// vite.config.ts
import vueJsxVapor from 'vue-jsx-vapor/vite'

export default { plugins: [vueJsxVapor()] }
```

`jsxImportSource` is `vue-jsx-vapor`, not `vue-jsx`.

## Vapor: the body runs once

Setup executes a single time; updates come from compiler-generated effects.
Return JSX, never a bare expression — `return ok.value ? <A /> : <B />` never
updates, `return <>{ok.value ? <A /> : <B />}</>` does.

## Lists use `VaporFor`

`.map()` rebuilds every row on change. `VaporFor` diffs by key and keeps one
effect scope per item.

```tsx
import { VaporFor } from 'vue-jsx-vapor'

const List = () => (
  <ul>
    <VaporFor in={users.value}>{(user, index) => <li>{user.name}</li>}</VaporFor>
  </ul>
)
```

`index` is a `ShallowRef<number>`, so read `index.value` in JS.

## Differences from `vue-jsx`

|                   | `vue-jsx-vapor`                          | `vue-jsx`                           |
| ----------------- | ---------------------------------------- | ----------------------------------- |
| Default output    | Vapor                                    | Virtual DOM                         |
| Plugin entry      | `vue-jsx-vapor/vite`                     | `vue-jsx/vite`                      |
| `jsxImportSource` | `vue-jsx-vapor`                          | `vue-jsx`                           |
| Mixed trees       | `interop: true`                          | `vaporInteropPlugin` from `vue`     |
| Vapor `h`         | `import { vaporH } from 'vue-jsx-vapor'` | `import { h } from 'vue-jsx/vapor'` |

## Migrating to `vue-jsx`

1. Swap the dependency and the plugin entry to `vue-jsx/vite`.
2. Set `jsxImportSource: "vue-jsx"`.
3. Add `vapor: true` to keep compiling the whole app as Vapor.
4. `interop: true` becomes `vaporInteropPlugin` from `vue`.
5. `vaporH` becomes `h` from `vue-jsx/vapor`.

## Pitfalls

- `inheritAttrs` defaults to `false`; spread `attrs` yourself or `class` and
  listeners are dropped.
- Vapor requires Vue 3.6+; on 3.5 the app fails at runtime.
