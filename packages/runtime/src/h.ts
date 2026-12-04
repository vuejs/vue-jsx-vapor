import * as Vue from 'vue'
import { createComponent, createProxyComponent, normalizeNode } from './vapor'
import type { EventHandlers } from './jsx'
import type { NodeChild } from './types'
import type {
  Block,
  Component,
  EmitsOptions,
  Fragment,
  FunctionalVaporComponent,
  Ref,
  Suspense,
  SuspenseProps,
  TeleportProps,
  VaporComponent,
  VaporComponentInstance,
  VaporTeleport,
} from 'vue'

type HTMLElementEventHandler = EventHandlers<{
  [K in keyof HTMLElementEventMap as `on${Capitalize<K>}`]: HTMLElementEventMap[K]
}>

type NodeRef =
  | string
  | Ref
  | ((ref: Element | VaporComponentInstance, refs: Record<string, any>) => void)
type ReservedProps = { key?: () => PropertyKey; ref?: NodeRef }
type RawProps = Record<string, any> & ReservedProps

type RawSlot = (...args: any[]) => NodeChild<() => NodeChild>
type RawChildren = NodeChild<() => NodeChild> | RawSlot
type RawSlots = Record<string, RawSlot>

// The following is a series of overloads for providing props validation of
// manually written render functions.

// element / custom element / resolve component
export function h<K extends string>(
  type: K,
  props?:
    | (RawProps &
        (K extends keyof HTMLElementTagNameMap ? HTMLElementEventHandler : {}))
    | null,
  children?: K extends keyof HTMLElementTagNameMap
    ? RawChildren
    : RawChildren | RawSlots,
): Block

// fragment
export function h(
  type: typeof Fragment,
  props?: ReservedProps | null,
  children?: RawChildren,
): Block

// teleport (target prop is required)
export function h(
  type: typeof VaporTeleport,
  props: RawProps & TeleportProps,
  children: RawChildren | RawSlots,
): Block

// suspense
export function h(
  type: typeof Suspense,
  props?: (RawProps & SuspenseProps) | null,
  children?: RawChildren | RawSlots,
): Block

// functional component
export function h<
  P,
  E extends EmitsOptions = {},
  S extends Record<string, any> = RawSlots,
>(
  type: FunctionalVaporComponent<P, E, S>,
  props?: (RawProps & P) | ({} extends P ? null : never),
  children?: RawChildren | S,
): Block

// catch all types
export function h(
  type: Component | VaporComponent,
  props?: RawProps,
  children?: RawChildren | RawSlots,
): Block

/*@__NO_SIDE_EFFECTS__*/
export function h(type: any, props?: any, children?: any): any {
  const { props: resolvedProps, key, ref } = resolveProps(props)
  const render = () => {
    const comp = createComponent(
      type,
      resolvedProps,
      children
        ? typeof children === 'object' && !Array.isArray(children)
          ? new Proxy(children, {
              get: (target, key, receiver) =>
                createProxyComponent(
                  Reflect.get(target, key, receiver),
                  normalizeNode,
                ),
            })
          : {
              default:
                typeof children === 'function'
                  ? createProxyComponent(children, normalizeNode)
                  : () => normalizeNode(children),
            }
        : undefined,
    )
    if (ref) {
      const setRef = Vue.createTemplateRefSetter()
      Vue.renderEffect(() => setRef(comp as any, ref as any))
    }
    return comp
  }
  return key ? Vue.createKeyedFragment(key, render) : render()
}

type ResolvedProps = {
  props: Record<string, any>
} & ReservedProps
const EVENT_REGEX = /^on[A-Z]/
function resolveProps(props?: Record<string, any>): ResolvedProps {
  const resolvedProps: ResolvedProps = { props: {} }
  if (props) {
    // eslint-disable-next-line no-restricted-syntax
    for (const p in props) {
      const isFuncton = typeof props[p] === 'function'
      if (p === 'key') {
        resolvedProps.key = isFuncton ? props[p] : () => props[p]
      } else if (p === 'ref') {
        resolvedProps.ref = props[p]
      } else if (EVENT_REGEX.test(p)) {
        resolvedProps.props[p] = () => props[p]
      } else {
        resolvedProps.props[p] = props[p]
      }
    }
    return resolvedProps
  }
  return resolvedProps
}
