// @vitest-environment happy-dom
//
// Regression test for vuejs/vue-jsx#90: `VaporFor` called `Vue.createFor`
// unconditionally and threw on the server. The markup asserted here is the SSR
// renderer's — one range pair around the rows, which the client never renders.
//
// The env aliases `vue` to the browser vapor build, so `createFor` exists: this
// file exercises the no-instance half of the guard, not the missing-export one.
// `vue/server-renderer` has to go through the same alias, or `renderToString`
// dies on `input.provide is not a function`.

import { createApp, createVNode } from 'vue'
import { expect, test } from 'vite-plus/test'
import { renderToString } from 'vue/server-renderer'
import { VaporFor } from '../src/vapor'

const rows = (list: any, getKey?: (item: any, index?: any) => any) =>
  createApp({
    setup: () => () =>
      createVNode('ul', null, [
        createVNode(VaporFor as any, { in: list, getKey }, {
          default: (item: any) => createVNode('li', null, String(item)),
        } as any),
      ]),
  })

// The exact markup, markers included: the array root becomes one fragment, so
// there is exactly one pair whatever the row count. What the assertions catch is
// a second pair — a row handed on as an array gets a fragment of its own.
const ssr = (list: any) => renderToString(rows(list))

test('renders one row per item on the server', async () => {
  expect(await ssr([1, 2])).toBe('<ul><!--[--><li>1</li><li>2</li><!--]--></ul>')
})

test('renders nothing for an empty source', async () => {
  expect(await ssr([])).toBe('<ul><!--[--><!--]--></ul>')
})

test('renders a single row', async () => {
  expect(await ssr([1])).toBe('<ul><!--[--><li>1</li><!--]--></ul>')
})

test('walks an object source by value, as v-for does', async () => {
  expect(await ssr({ a: 1, b: 2 })).toBe('<ul><!--[--><li>1</li><li>2</li><!--]--></ul>')
})

test('walks a range from 1, as v-for does', async () => {
  expect(await ssr(3)).toBe('<ul><!--[--><li>1</li><li>2</li><li>3</li><!--]--></ul>')
})

test('walks an iterable source, as v-for does', async () => {
  // The set is the one source kind whose slot arguments are easy to get wrong:
  // `renderList` reports its key as the position and its index as `undefined`,
  // where a plain object reports the key and the position.
  expect(await ssr(new Set(['p', 'q']))).toBe('<ul><!--[--><li>p</li><li>q</li><!--]--></ul>')
})

test('keys rows with getKey, so the client can claim them back', async () => {
  const keyed = createApp({
    setup: () => () =>
      createVNode('ul', null, [
        createVNode(VaporFor as any, { in: [{ id: 7 }], getKey: (i: any) => i.id }, {
          // With `getKey` the slot is handed the row's ref, as on the client:
          // the value can be replaced when the key survives a reorder.
          default: (item: any) => createVNode('li', null, String(item.value.id)),
        } as any),
      ]),
  })
  expect(await renderToString(keyed)).toBe('<ul><!--[--><li>7</li><!--]--></ul>')
})

test('hands the slot the client refs, not the values', async () => {
  // `renderList` reports plain values, but the slot is written against
  // `createFor`'s refs: `key` is the property name for an object source and the
  // position otherwise, `index` the position for an object source and
  // `undefined` otherwise.
  const walk = (list: any) =>
    createApp({
      setup: () => () =>
        createVNode('ul', null, [
          createVNode(VaporFor as any, { in: list }, {
            default: (item: any, key: any, index: any) =>
              createVNode('li', null, `${key.value}:${item}:${index.value}`),
          } as any),
        ]),
    })
  expect(await renderToString(walk({ a: 1, b: 2 }))).toBe(
    '<ul><!--[--><li>a:1:0</li><li>b:2:1</li><!--]--></ul>',
  )
  expect(await renderToString(walk(['x']))).toBe('<ul><!--[--><li>0:x:undefined</li><!--]--></ul>')
})
