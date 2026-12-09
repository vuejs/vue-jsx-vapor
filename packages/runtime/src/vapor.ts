import {
  EffectScope,
  Fragment,
  getCurrentInstance,
  useAttrs,
  renderList,
  shallowRef,
  type Block,
  type ComponentObjectPropsOptions,
  type ComponentTypeEmits,
  type DefineVaporComponent,
  type DefineVaporSetupFnComponent,
  type EmitFn,
  type EmitsOptions,
  type ExtractPropTypes,
  type ShallowRef,
  type VaporComponent,
  type VaporComponentOptions,
  type VaporRenderResult,
  type VaporSlot,
} from 'vue'
import * as Vue from 'vue'
import type { EmitFnToEmits, ExposedToProps, NodeChild, SlotsToProps } from './types'

// component

/*@__NO_SIDE_EFFECTS__*/
export function defineVaporSSRComponent(
  comp: VaporComponent,
  extraOptions: VaporComponent,
): VaporComponent {
  if (typeof comp === 'function') {
    return Object.assign({ name: comp.name }, extraOptions, {
      setup(props: any, ctx: any) {
        // @ts-ignore
        const result = comp(props, ctx)
        return () => result
      },
      __vapor: true,
    })
  }
  const setup = comp.setup
  if (setup) {
    comp.setup = (props, ctx) => {
      const result = setup(props, ctx)
      return () => result
    }
  }
  comp.__vapor = true
  return comp
}

/**
 * Wraps a function component so that it can be hot updated in place.
 *
 * Vue patches an update only through `render` (`rerender` replaces it, `reload`
 * copies properties), while a mount calls the component itself, so the wrapper
 * has to stay a forwarder reading `render.__hmrImpl` — the one property both
 * update paths replace. `impl` alone would keep running the old body.
 *
 * Vapor calls `render(state, props)` but mounts the component as
 * `(props, instance)`, so the render adapter rebuilds the mount signature,
 * reading the instance from `currentInstance`.
 *
 * The component declares exactly two named parameters — Vue passes `null`
 * instead of the context when a function component declares fewer than two
 * (`render.length > 1`) — plus a rest tail, because the compiler wraps by name
 * convention and a wrapped binding may be an ordinary function (e.g. a hook)
 * called with more arguments than a component's `(props, instance)`.
 */
/*@__NO_SIDE_EFFECTS__*/
export function defineVaporHmrComponent(impl: (...args: any[]) => any) {
  const component: any = (props: any, instance: any, ...rest: any[]) =>
    component.render.__hmrImpl(props, instance, ...rest)
  component.render = (_state: any, props: any) =>
    // @ts-ignore `currentInstance` is not part of vue's public types, runtime
    // vapor keeps the instance being rendered on it
    component(props, Vue.currentInstance)
  component.render.__hmrImpl = impl
  return component
}

type Tail<T extends any[]> = T extends [any, ...infer R] ? R : never

export const createComponent = (
  type: VaporComponent | typeof Fragment | string,
  ...args: Tail<Parameters<typeof Vue.createComponentWithFallback>>
) => {
  if (type === Fragment) {
    const slots = args[1]
    return slots
      ? typeof slots === 'function'
        ? slots()
        : typeof slots.default === 'function'
          ? slots.default()
          : []
      : []
  }
  return Vue.createComponentWithFallback(
    createProxyComponent(Vue.resolveDynamicComponent(type) as VaporComponent),
    ...args,
  )
}

const proxyCache = new WeakMap()
export function createProxyComponent(type: VaporComponent, normalizeNode?: (node: any) => Block) {
  if (typeof type === 'function') {
    const existing = proxyCache.get(type)
    if (existing) return existing

    // @ts-ignore
    const i = Vue.currentInstance || getCurrentInstance()
    const proxy = new Proxy(type, {
      apply(target, ctx, args) {
        // @ts-ignore
        if (typeof target.__setup === 'function') {
          // @ts-ignore
          target.__setup.apply(ctx, args)
        }
        const node = Reflect.apply(target, ctx, args)
        return normalizeNode ? normalizeNode(node) : node
      },
      get(target, p, receiver) {
        const result = Reflect.get(target, p, receiver)
        if (p === '__vapor' && result === undefined && i && i.appContext.vapor) {
          return true
        }
        return result
      },
    })
    proxyCache.set(type, proxy)
    return proxy
  }
  return type
}

// block

export function normalizeNode(node: NodeChild): Block {
  if (node == null || typeof node === 'boolean') {
    return document.createComment('')
  } else if (Array.isArray(node) && node.length) {
    return node.map(normalizeNode)
  } else if (isBlock(node)) {
    return node
  } else if (typeof node === 'function') {
    return resolveValues([node], undefined, true)[0]
  } else {
    // strings and numbers
    return document.createTextNode(String(node))
  }
}

export function isBlock(val: NonNullable<unknown>): val is Block {
  return (
    val instanceof Node || Array.isArray(val) || Vue.isVaporComponent(val) || Vue.isFragment(val)
  )
}

// node

function createFragment(nodes: Block, anchor: Node | undefined = document.createTextNode('')) {
  const frag = new Vue.VaporFragment(nodes)
  frag.anchor = anchor
  return frag
}

function normalizeBlock(node: any, anchor?: Node, processFunction = false): Block {
  if (node instanceof Node || Vue.isFragment(node)) {
    return node
  } else if (Vue.isVaporComponent(node)) {
    return createFragment(node, anchor)
  } else if (Array.isArray(node)) {
    return createFragment(
      node.map((i) => normalizeBlock(i, undefined, processFunction)),
      anchor,
    )
  } else if (processFunction && typeof node === 'function') {
    return resolveValues([node], anchor, true)[0]
  } else {
    const result = node == null || typeof node === 'boolean' ? '' : String(node)
    if (anchor) {
      anchor.textContent = result
      return anchor
    } else {
      return document.createTextNode(result)
    }
  }
}

function resolveValue(
  current: Block | undefined,
  value: any,
  anchor?: Node,
  processFunction = false,
) {
  anchor = anchor || (current instanceof Node && current.nodeType === 3 ? current : undefined)
  const node = normalizeBlock(value, anchor, processFunction)
  if (current) {
    if (Vue.isFragment(current)) {
      if (current.anchor && current.anchor.parentNode) {
        Vue.remove(current.nodes, current.anchor.parentNode)
        Vue.insert(node, current.anchor.parentNode, current.anchor)
        if (!anchor) current.anchor.parentNode.removeChild(current.anchor)
        // @ts-ignore
        if (current.scope) current.scope.stop()
      }
    } else if (current instanceof Node) {
      if (current.nodeType === 3 && (!(node instanceof Node) || node.nodeType !== 3)) {
        current.textContent = ''
      }
      if (Vue.isFragment(node) && current.parentNode) {
        Vue.insert(node, current.parentNode, current)
        if (!anchor || current.nodeType !== 3) {
          current.parentNode.removeChild(current)
        }
      } else if (node instanceof Node) {
        if (current.nodeType === 3 && node.nodeType === 3) {
          current.textContent = node.textContent
          return current
        } else if (current.parentNode) {
          current.parentNode.replaceChild(node, current)
        }
      }
    }
  }
  return node
}

function resolveValues(values: any[] = [], _anchor?: Node, processFunction = false) {
  const nodes: Block[] = []
  const scopes: EffectScope[] = []
  for (const [index, value] of values.entries()) {
    // The anchor is a write target for the last value only — `setNodes` reads it back
    // from the last result.
    const anchor = index === values.length - 1 ? _anchor : undefined
    if (typeof value === 'function') {
      Vue.renderEffect(() => {
        if (scopes[index]) scopes[index].stop()
        scopes[index] = new EffectScope()
        nodes[index] = scopes[index].run(() =>
          resolveValue(nodes[index], value(), anchor, processFunction),
        )!
      })
    } else {
      nodes[index] = resolveValue(nodes[index], value, anchor, processFunction)
    }
  }
  return nodes
}

export function setNodes(anchor: Node, ...values: any[]) {
  const resolvedValues = resolveValues(values, anchor)
  // The anchor is the template's blank text node. When the last value is text,
  // `normalizeBlock` reuses it as the write target and it comes back already holding the
  // content; otherwise the values are inserted *before* it and the placeholder would
  // survive as a stray space. Reading the last result rather than searching assumes
  // `resolveValues` hands the anchor to the last value only — the two move together.
  if (resolvedValues[resolvedValues.length - 1] !== anchor) anchor.textContent = ''
  if (anchor.parentNode) Vue.insert(resolvedValues, anchor.parentNode, anchor)
}

export function createNodes(...values: any[]) {
  return resolveValues(values)
}

export function normalizeVaporSlots(slots: any) {
  if (typeof slots === 'function') {
    return { name: 'default', fn: slots }
  } else if (Object.prototype.toString.call(slots) === '[object Object]' && !isBlock(slots)) {
    return Object.entries(slots).map(([name, fn]) => ({ name, fn }))
  } else {
    return {
      name: 'default',
      fn: () => createNodes(slots),
    }
  }
}

// defineVaporComponent

type SlotsType = Record<string, VaporSlot>

// overload 1: direct setup function
// (uses user defined props interface)
export function defineVaporComponent<
  Props extends Record<string, any>,
  Emits extends EmitsOptions = {},
  RuntimeEmitsKeys extends string = string,
  Slots extends SlotsType = SlotsType,
  Exposed extends Record<string, any> = Record<string, any>,
  TypeBlock extends Block = Block,
  Emit = EmitFn<Emits>,
>(
  setup: (
    this: void,
    props: Props,
    ctx: {
      emit: Emit
      slots: Slots
      attrs: Record<string, any>
      expose: (exposed?: Exposed) => void
    },
  ) => VaporRenderResult<TypeBlock> | void,
  extraOptions?: VaporComponentOptions<
    (keyof NoInfer<Props>)[],
    Emits,
    RuntimeEmitsKeys,
    Slots,
    Exposed
  > &
    ThisType<void>,
): DefineVaporSetupFnComponent<
  Props & ExposedToProps<Exposed> & SlotsToProps<Slots>,
  [keyof Emits] extends [never] ? EmitFnToEmits<Emit> : Emits,
  Slots,
  Exposed,
  TypeBlock
>
export function defineVaporComponent<
  Props extends Record<string, any>,
  Emits extends EmitsOptions = {},
  RuntimeEmitsKeys extends string = string,
  Slots extends SlotsType = SlotsType,
  Exposed extends Record<string, any> = Record<string, any>,
  TypeBlock extends Block = Block,
  Emit = EmitFn<Emits>,
>(
  this: void,
  setup: (
    props: Props,
    ctx: {
      emit: Emit
      slots: Slots
      attrs: Record<string, any>
      expose: (exposed?: Exposed) => void
    },
  ) => VaporRenderResult<TypeBlock> | void,
  extraOptions?: VaporComponentOptions<
    ComponentObjectPropsOptions<Props>,
    Emits,
    RuntimeEmitsKeys,
    Slots,
    Exposed
  > &
    ThisType<void>,
): DefineVaporSetupFnComponent<
  Props & SlotsToProps<Slots> & ExposedToProps<Exposed>,
  [keyof Emits] extends [never] ? EmitFnToEmits<Emit> : Emits,
  Slots,
  Exposed,
  TypeBlock
>

// overload 2: defineVaporComponent with options object, infer props from options
export function defineVaporComponent<
  // props
  TypeProps,
  RuntimePropsOptions extends ComponentObjectPropsOptions = ComponentObjectPropsOptions,
  RuntimePropsKeys extends string = string,
  // emits
  TypeEmits extends ComponentTypeEmits = {},
  RuntimeEmitsOptions extends EmitsOptions = {},
  RuntimeEmitsKeys extends string = string,
  Slots extends SlotsType = SlotsType,
  Exposed extends Record<string, any> = Record<string, any>,
  // resolved types
  ResolvedEmits extends EmitsOptions = {} extends RuntimeEmitsOptions
    ? EmitFnToEmits<EmitFn<TypeEmits>>
    : RuntimeEmitsOptions,
  InferredProps = unknown extends TypeProps
    ? string extends RuntimePropsKeys
      ? ComponentObjectPropsOptions extends RuntimePropsOptions
        ? {}
        : ExtractPropTypes<RuntimePropsOptions>
      : { [key in RuntimePropsKeys]?: any }
    : TypeProps,
  TypeRefs extends Record<string, unknown> = {},
  TypeBlock extends Block = Block,
>(
  options: VaporComponentOptions<
    RuntimePropsOptions | RuntimePropsKeys[],
    ResolvedEmits,
    RuntimeEmitsKeys,
    Slots,
    Exposed,
    TypeBlock,
    InferredProps
  > & {
    // allow any custom options
    [key: string]: any
  } & ThisType<void>,
): DefineVaporComponent<
  RuntimePropsOptions,
  RuntimePropsKeys,
  InferredProps,
  ResolvedEmits,
  RuntimeEmitsKeys,
  Slots,
  Exposed extends VaporRenderResult ? Record<string, any> : Exposed,
  TypeBlock,
  TypeRefs,
  // MakeDefaultsOptional - if TypeProps is provided, set to false to use
  // user props types verbatim
  unknown extends TypeProps ? true : false
>

/*@__NO_SIDE_EFFECTS__*/
export function defineVaporComponent(options: any, extraOptions?: any) {
  const comp =
    typeof options === 'function'
      ? Object.assign({ name: options.name }, extraOptions, { setup: options })
      : options
  if (comp) {
    if (!('inheritAttrs' in comp)) comp.inheritAttrs = false
    if (comp.setup && !comp.props) {
      const setup = comp.setup
      comp.setup = (_props: any, ctx: any) => setup(ctx ? ctx.attrs : useAttrs(), ctx)
    }
    comp.__vapor = true
  }
  return comp
}

// components

type VaporForSlots<T, Item, GetKey> = {
  default: (
    ...args: string extends keyof Item
      ? [
          item: GetKey extends undefined ? T[keyof T] : ShallowRef<T[keyof T]>,
          key: ShallowRef<keyof T>,
          index: ShallowRef<number>,
        ]
      : [item: GetKey extends undefined ? Item : ShallowRef<Item>, index: ShallowRef<number>]
  ) => any
}

export const VaporFor = <
  T extends any[] | Record<any, any> | number | string | Set<any> | Map<any, any>,
  Item = T extends number
    ? number
    : T extends string
      ? string
      : T extends any[]
        ? T[number]
        : T extends Iterable<infer T1>
          ? T1
          : Record<any, any>,
  GetKeyDefault = (
    ...args: string extends keyof Item
      ? [item: T[keyof T], key: keyof T, index: number]
      : [item: Item, index: number]
  ) => any,
  GetKey extends GetKeyDefault | null | undefined = undefined,
>(
  props: {
    in: T
    getKey?: GetKey extends undefined ? GetKeyDefault : GetKey
  } & SlotsToProps<VaporForSlots<T, Item, GetKey>>,
  {
    slots,
  }: {
    slots: VaporForSlots<T, Item, GetKey>
  },
): Block => {
  // The server has no vapor runtime, so `createFor` is missing there — except
  // when `vue` is aliased to the browser build, where it exists but only warns.
  // `currentInstance` (set by vapor's `setupComponent`, never on the server) is
  // the real divider; `getCurrentInstance()` drops vapor instances.
  if (!Vue.createFor || !(Vue as any).currentInstance) {
    return serverFor(props, slots) as Block
  }
  return Vue.createFor(
    () => props.in as any,
    (item, key, index) => {
      return slots.default
        ? slots.default(
            // @ts-ignore
            props.getKey === undefined ? item.value : item,
            key,
            index,
          )
        : []
    },
    props.getKey === undefined ? (item) => item : (props.getKey as any),
  )
}
VaporFor.__vapor = true

// Server half: vnodes instead of a block, with the arguments `createFor` would
// have passed. `renderList` is v-for's walker — the copy on `vue`, since the
// browser build inlines its own internals.
function serverFor(props: any, slots: any): Block | null {
  if (!slots.default) return null
  const keyed = props.getKey !== undefined
  return renderList(props.in as any, (value: any, key: any, index: any) => {
    // `shallowRef(value)` returns the value itself when it is already a ref.
    const valueRef = shallowRef()
    valueRef.value = value
    const row = slots.default(keyed ? valueRef : value, shallowRef(key), shallowRef(index)) as any[]
    // A slot returns an array even for a single root; passed on as is, every row
    // would get a fragment of its own.
    return row.length > 1 ? Vue.createVNode(Fragment, null, row) : (row[0] ?? null)
  }) as Block
}
