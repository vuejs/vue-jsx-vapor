---
name: vue-jsx
description: Write Vue 3 JSX with the vue-jsx compiler (Oxc/Rust, formerly vue-jsx-vapor). Use when adding JSX/TSX to a Vue app, when Vapor JSX renders once and never updates, when choosing Vapor vs Virtual DOM output, or when JSX types are wrong.
---

# vue-jsx

Rust/Oxc compiler for Vue JSX. Virtual DOM output by default, Vapor on request.
Docs: https://vuejsx.dev · Playground: https://repl.vuejsx.dev

## Setup

```bash
pnpm add vue-jsx
pnpm add vue@3.6.0-rc.18   # only for Vapor
```

```ts
// vite.config.ts
import vueJsx from 'vue-jsx/vite'

export default { plugins: [vueJsx()] }
```

```json
// tsconfig.json
{ "compilerOptions": { "jsx": "preserve", "jsxImportSource": "vue-jsx" } }
```

`jsxImportSource` is required — there is no global `JSX` namespace, import it with
`import type { JSX } from 'vue-jsx'`. In a mixed React repo use a per-file pragma
instead: `/** @jsxImportSource vue-jsx */`.

## Modes

| Mode                  | Enable                                  | Mount with                         |
| --------------------- | --------------------------------------- | ---------------------------------- |
| Virtual DOM (default) | `vueJsx()`                              | `createApp`                        |
| Vapor, whole app      | `vueJsx({ vapor: true })`               | `createVaporApp`                   |
| Vapor, incremental    | `.vapor.tsx`, or `defineVaporComponent` | `createApp` + `vaporInteropPlugin` |

Vapor needs Vue 3.6+; on 3.5 the app fails at runtime.

## Vapor: the body runs once

Setup executes a single time. Updates come from effects the compiler generates,
so anything it cannot see as a JSX position is a snapshot.

| Return                                         | Reactive |
| ---------------------------------------------- | -------- |
| `return ok.value ? <A /> : <B />`              | no       |
| `return ok.value && <A />`                     | no       |
| `if (ok.value) return <A />`                   | no       |
| `return <>{ok.value ? <A /> : <B />}</>`       | yes      |
| `return <div>{ok.value ? <A /> : <B />}</div>` | yes      |

**Return JSX, never a bare expression.** Put the conditional in a fragment or in
an element's children.

## Vapor: lists use `VaporFor`

`.map()` is wrapped in an effect, but every change stops the list's scope and
rebuilds each row — focus, input value and scroll position are lost. `VaporFor`
keeps one scope per item and diffs by key.

```tsx
import { VaporFor } from 'vue-jsx'

const List = () => (
  <ul>
    <VaporFor in={users.value}>{(user, index) => <li>{user.name}</li>}</VaporFor>
  </ul>
)
```

- `index` is a `ShallowRef<number>` — read `index.value` in JS.
- Key defaults to the item. Pass `getKey` when items get replaced; the slot then
  receives each item as a `ShallowRef`.
- Sources: arrays, strings, numbers, objects, `Set`, `Map`.
- **Two different `For`s.** `For` from `vue-jsx/vapor` is the same component as
  `VaporFor` (just shorter). `For` from `vue-jsx` is the Virtual DOM one — put a
  `key` on the returned root, or use plain `.map()`.

## Components

```tsx
import { defineComponent, defineVaporComponent } from 'vue-jsx'

const A = defineComponent((props) => {
  return () => <button>{props.count}</button> // Virtual DOM: returns a render fn
})

const B = defineVaporComponent((props) => (
  <button>{props.count}</button> // Vapor: returns the block
))
```

Mixing the two return shapes is a runtime error, not a type error.

`inheritAttrs` defaults to `false` and attrs act as props: spread `{...attrs}`
yourself, and `props.title` works even when `props` is not declared.

## Typing components

`defineComponent` takes a setup function: props are the first parameter, and
`emit` / `slots` / `expose` are on the second. Annotate that signature and every
attribute at the call site follows from it:

```tsx
import { ref } from 'vue'
import type { EmitFn, Ref } from 'vue'
import { defineComponent } from 'vue-jsx'

const Stepper = defineComponent(
  (
    props: { init: number },
    {
      emit,
      slots,
      expose,
    }: {
      emit: EmitFn<{ change: [value: number] }>
      slots: { default?: (scope: { value: Ref<number> }) => any }
      expose: (exposed: { reset: () => void }) => void
    },
  ) => {
    const value = ref(props.init)
    expose({ reset: () => (value.value = props.init) })
    return () => (
      <button onClick={() => emit('change', ++value.value)}>{slots.default?.({ value })}</button>
    )
  },
)
```

Each attribute at the call site comes from one of those three:

```tsx
const App = () => (
  <Stepper
    init={1} // props
    onChange={(value) => value.toFixed()} // emit -> onX
    ref={(exposed) => exposed?.reset()} // expose -> ref argument
  >
    {({ value }) => <b>{value.value}</b>}
  </Stepper>
)
```

- `emit('change', n)` becomes an `onChange` prop — never declare it yourself.
- `slots` types the children: a default slot can be a function child, an object of
  functions gives named slots.
- `expose({...})` becomes the `ref` argument, unwrapped, so it is
  `{ reset: () => void } | null`.
- Declaring `props` / `emits` / `slots` as a second options argument instead does
  not type `expose` — `ref` then falls back to the component instance. Annotate
  the setup signature.

No plugin: this is `JSX.LibraryManagedAttributes` in `vue-jsx/jsx-runtime`.

## Syntax notes

- Lowercase tags are always intrinsic elements, kebab-case included. Components
  need an uppercase identifier or a member expression.
- `class`, not `className` — `className` skips Vue's class normalization.
- Children are the default slot; named slots are an object of functions:
  `<Comp>{{ header: () => <h1>Title</h1> }}</Comp>`.
- `vue-jsx/vapor` exports the Vapor-only helpers: `For` (an alias of `VaporFor`),
  `KeepAlive`, `Teleport`, `Transition`, `TransitionGroup`, `h`.

## Compiler options

| Option       | Default | Notes                                       |
| ------------ | ------- | ------------------------------------------- |
| `vapor`      | `false` | compile all matched JSX as Vapor            |
| `optimize`   | `true`  | VDOM only: slots, handler caching, hoisting |
| `mergeProps` | `true`  | Vue's `mergeProps` for spreads              |
| `hmr`        | `false` | Vite dev turns it on                        |
| `sourceMap`  | `false` | —                                           |

## Pitfalls

- Missing `jsxImportSource` gives missing or wrong JSX types.
- A `defineComponent` that ignores `attrs` silently drops `class`, `style` and
  listeners from the parent.
- VDOM and Vapor trees need `vaporInteropPlugin` to cross.
