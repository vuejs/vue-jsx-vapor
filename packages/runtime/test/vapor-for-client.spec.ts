// @vitest-environment happy-dom
//
// The other half of vuejs/vue-jsx#90. The SSR fix branched on
// `!getCurrentInstance()`, but that getter drops vapor instances by design
// (`currentInstance && !currentInstance.vapor ? ... : currentRenderingInstance`)
// and vapor never sets `currentRenderingInstance` — so it is null on the
// client too, and every vapor render took the server branch and returned
// vnodes where a block was required ("Functional vapor component must return
// a block directly"). The guard now tests `createFor`'s own preconditions:
// the export, and the `currentInstance` it reads.

import { createComponent, createVaporApp } from 'vue'
import { expect, test } from 'vite-plus/test'
import { VaporFor } from '../src/vapor'

const li = (text: string) => {
  const el = document.createElement('li')
  el.textContent = text
  return el
}

const rows = (list: any) =>
  createVaporApp({
    setup: () =>
      createComponent(
        VaporFor as any,
        { in: list } as any,
        { default: (item: any) => li(String(item)) } as any,
      ) as any,
  })

// `createFor` leaves its own anchor comment where the rows end.
const mount = (app: any) => {
  const el = document.createElement('div')
  app.mount(el)
  return el.innerHTML.replace('<!--for-->', '')
}

test('renders one row per item in a vapor app', () => {
  expect(mount(rows([1, 2]))).toBe('<li>1</li><li>2</li>')
})

test('renders no rows for an empty source', () => {
  expect(mount(rows([]))).toBe('')
})

test('walks an object source, as v-for does', () => {
  expect(mount(rows({ a: 1, b: 2 }))).toBe('<li>1</li><li>2</li>')
})

// The contract the server half has to reproduce. `createFor` hands the slot
// refs, not values — `key` the property name for an object source and the
// position otherwise, `index` the position for an object source and
// `undefined` otherwise — and the row's own ref as `item` once `getKey` is set.
test('hands the slot refs for key and index', () => {
  const walk = (list: any) =>
    createVaporApp({
      setup: () =>
        createComponent(
          VaporFor as any,
          { in: list } as any,
          {
            default: (item: any, key: any, index: any) => li(`${key.value}:${item}:${index.value}`),
          } as any,
        ) as any,
    })
  expect(mount(walk({ a: 1, b: 2 }))).toBe('<li>a:1:0</li><li>b:2:1</li>')
  expect(mount(walk(['x']))).toBe('<li>0:x:undefined</li>')
})

test('hands the slot the row ref when getKey is set', () => {
  const app = createVaporApp({
    setup: () =>
      createComponent(
        VaporFor as any,
        // vapor props are getters, so a function prop is the getter's value
        { in: [{ id: 7 }], getKey: () => (i: any) => i.id } as any,
        { default: (item: any) => li(String(item.value.id)) } as any,
      ) as any,
  })
  expect(mount(app)).toBe('<li>7</li>')
})
