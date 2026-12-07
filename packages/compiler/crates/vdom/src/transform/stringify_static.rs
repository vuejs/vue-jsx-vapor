use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  Expression, JSXAttribute, JSXAttributeItem, JSXAttributeName, JSXAttributeValue, JSXChild,
  JSXElement, Str,
};
use rustc_hash::FxHashMap as HashMap;

use common::{
  check::{
    get_directive_name, get_namespace, is_html_annotation_xml, is_known_html_attr,
    is_known_mathml_attr, is_known_svg_attr, is_void_tag,
  },
  options::TransformOptions,
  text::{decode_attr_value, escape_html, get_tag_name, resolve_jsx_text},
};

use oxc_span::{GetSpan, SPAN, Span};
use phf::phf_set;

use crate::{ast::NodeTypes, transform::TransformContext};

pub enum StringifyThresholds {
  ElementWithBindingCount = 5,
  NodeCount = 20,
}

/// The namespace an element lives in, carried down the walk the way the
/// template parser stamps `node.ns` on every element.
#[derive(Clone, Copy, Default)]
pub struct NsContext<'a> {
  pub tag: Option<&'a str>,
  pub ns: i32,
  pub is_html_annotation_xml: bool,
}

impl<'a> NsContext<'a> {
  pub fn of(
    node: &JSXElement<'a>,
    parent: NsContext<'a>,
    options: &'a TransformOptions<'a>,
  ) -> Self {
    let tag = get_tag_name(node, options);
    Self {
      tag: Some(tag),
      ns: get_namespace(tag, parent.tag, parent.ns, parent.is_html_annotation_xml),
      is_html_annotation_xml: is_html_annotation_xml(node),
    }
  }
}

/// Turn eligible cached static trees into stringified static nodes, e.g.
///
/// ```js
/// const _hoisted_1 = _createStaticVNode(`<div class="foo">bar</div>`)
/// ```
///
/// A single static vnode can contain stringified content for **multiple**
/// consecutive nodes (element and plain text), called a "chunk".
/// `@vue/runtime-dom` will create the content via innerHTML in a hidden
/// container element and insert all the nodes in place. The call must also
/// provide the number of nodes contained in the chunk so that during hydration
/// we can know how many nodes the static vnode should adopt.
///
/// The optimization scans a children list that contains cached nodes, and
/// tries to find the largest chunk of consecutive cached nodes before running
/// into a non-cached node or the end of the list. A chunk is then converted
/// into a single static vnode and replaces the cache expression of the first
/// node in the chunk. Other nodes in the chunk are considered "merged" and
/// therefore removed from both the cache list and the children array.
///
/// Returns the static calls that have to replace a cache expression, keyed by
/// the span of the first node of their chunk. When `is_parent_cached` the
/// calls are written into `children` directly, since the whole array is
/// already the value of the parent's cache expression.
pub fn stringify_static<'a>(
  children: &mut oxc_allocator::Vec<'a, JSXChild<'a>>,
  context: &TransformContext<'a>,
  codegen_map: &mut HashMap<Span, NodeTypes<'a>>,
  // spans of the cached children, in document order
  cached: &[Span],
  is_parent_cached: bool,
  parent_ns: NsContext<'a>,
) -> HashMap<Span, Expression<'a>> {
  let mut static_chunks = HashMap::default();

  // No bail for slot content. Upstream needs one because its `cacheStatic`
  // walks the tree and splices `parent.children`, which is not necessarily the
  // array a slot returns. Here `build_slots` moves a component's children out
  // of `node.children` (`take_in`), so slot content is normally gone from this
  // pass altogether; the one shape that keeps it in place is `v-slots`
  // together with implicit children, and there the list spliced here is exactly
  // the one codegen turns into the default slot.

  let mut nc = 0; // current node count
  let mut ec = 0; // current element with binding count
  let mut current_chunk: Vec<usize> = Vec::new();

  let mut i = 0;
  while i < children.len() {
    let child = &children[i];
    let is_cached = is_parent_cached
      || cached
        .binary_search_by_key(&child.span().start, |span| span.start)
        .is_ok();
    if is_cached && let Some((node_count, binding_count)) = analyze_node(child, context, parent_ns)
    {
      // node is stringifiable, record state
      nc += node_count;
      ec += binding_count;
      current_chunk.push(i);
      i += 1;
      continue;
    }
    // we only reach here if we ran into a node that is not stringifiable
    // check if currently analyzed nodes meet criteria for stringification.
    // adjust iteration index
    i -= stringify_current_chunk(
      children,
      &current_chunk,
      i,
      nc,
      ec,
      context,
      codegen_map,
      is_parent_cached,
      parent_ns,
      &mut static_chunks,
    );
    // reset state
    nc = 0;
    ec = 0;
    current_chunk.clear();
    i += 1;
  }
  // in case the last node was also stringifiable
  stringify_current_chunk(
    children,
    &current_chunk,
    i,
    nc,
    ec,
    context,
    codegen_map,
    is_parent_cached,
    parent_ns,
    &mut static_chunks,
  );

  static_chunks
}

#[allow(clippy::too_many_arguments)]
fn stringify_current_chunk<'a>(
  children: &mut oxc_allocator::Vec<'a, JSXChild<'a>>,
  current_chunk: &[usize],
  current_index: usize,
  nc: usize,
  ec: usize,
  context: &TransformContext<'a>,
  codegen_map: &mut HashMap<Span, NodeTypes<'a>>,
  is_parent_cached: bool,
  parent_ns: NsContext<'a>,
  static_chunks: &mut HashMap<Span, Expression<'a>>,
) -> usize {
  if nc < StringifyThresholds::NodeCount as usize
    && ec < StringifyThresholds::ElementWithBindingCount as usize
  {
    return 0;
  }

  let mut content = String::new();
  for &index in current_chunk {
    // a partial buffer is fine: on bail it gets dropped
    if stringify_node(&children[index], context, parent_ns, &mut content).is_none() {
      return 0;
    }
  }

  // combine all currently eligible nodes into a single static vnode call
  let ast = context.ast;
  let static_call = Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(SPAN, context.options.helper("_createStaticVNode"), ast),
    None,
    ArenaVec::from_array_in(
      [
        Expression::new_string_literal(SPAN, Str::from_str_in(&content, ast), None, ast).into(),
        // the 2nd argument indicates the number of DOM nodes this static vnode
        // will insert / hydrate
        Expression::new_numeric_literal(SPAN, current_chunk.len() as f64, None, ast).into(),
      ],
      ast,
    ),
    false,
    ast,
  );

  let delete_count = current_chunk.len() - 1;

  if is_parent_cached {
    // if the parent is cached, then `children` is also the value of the
    // cache expression. Just replace the corresponding range in the cached
    // list with the static call.
    let start = current_index - current_chunk.len();
    for index in (start + 1..current_index).rev() {
      children.remove(index);
    }
    let head = &mut children[start];
    let span = head.span();
    codegen_map.remove(&span);
    *head = JSXChild::new_expression_container(span, static_call.into(), ast);
  } else {
    // replace the first node's hoisted expression with the static vnode call
    static_chunks.insert(children[current_chunk[0]].span(), static_call);
    for index in (current_chunk[0] + 1..current_index).rev() {
      let merged = children.remove(index);
      // dropping the codegen entry is what keeps the merged node out of the
      // generated children array
      codegen_map.remove(&merged.span());
    }
  }

  delete_count
}

fn is_stringifiable_attr(name: &str, ns: i32) -> bool {
  (if ns == 0 {
    is_known_html_attr(name)
  } else if ns == 1 {
    is_known_svg_attr(name)
  } else if ns == 2 {
    is_known_mathml_attr(name)
  } else {
    false
  }) || name.starts_with("data-")
    || name.starts_with("aria-")
}

static NON_STRINGIFIABLE: phf::Set<&'static str> = phf_set! {
  "caption", "thead", "tr", "th", "tbody", "td", "tfoot", "colgroup", "col"
};
fn is_non_stringifiable(tag: &str) -> bool {
  NON_STRINGIFIABLE.contains(tag)
}

/// `find_prop(node, vec!["v-once"])` without the per-call `Vec` allocation.
fn has_v_once(node: &JSXElement) -> bool {
  node.opening_element.attributes.iter().any(|item| {
    let JSXAttributeItem::Attribute(attr) = item else {
      return false;
    };
    let name = match &attr.name {
      JSXAttributeName::Identifier(name) => name.name.as_str(),
      JSXAttributeName::NamespacedName(name) => name.namespace.name.as_str(),
    };
    name.split('_').next() == Some("v-once")
  })
}

/// Counts what a cached child contributes to a chunk candidate.
///
/// - `None`: the child cannot be serialized as HTML
/// - `Some((nc, ec))` where
///   - `nc` is the number of nodes inside
///   - `ec` is the number of elements with attributes inside
///
/// The tag-level rules (placement constraints, `v-once`) only apply to the node
/// handed in, matching upstream's `analyzeNode`; descendants are only checked
/// by `walk`.
fn analyze_node<'a>(
  child: &JSXChild<'a>,
  context: &TransformContext<'a>,
  parent_ns: NsContext<'a>,
) -> Option<(usize, usize)> {
  let node = match child {
    JSXChild::Element(node) => node,
    // plain text is static markup
    JSXChild::Text(_) => return Some((1, 0)),
    // anything `{...}` bails: only fully static markup is stringified
    _ => return None,
  };
  let ns = NsContext::of(node, parent_ns, context.options);
  if is_non_stringifiable(ns.tag.unwrap_or_default()) {
    return None;
  }

  // v-once nodes should not be stringified
  if has_v_once(node) {
    return None;
  }

  let mut nc = 1; // node count
  let mut ec = usize::from(!node.opening_element.attributes.is_empty()); // element w/ binding count
  walk(node, ns, context, &mut nc, &mut ec).then_some((nc, ec))
}

fn walk<'a>(
  node: &JSXElement<'a>,
  ns: NsContext<'a>,
  context: &TransformContext<'a>,
  nc: &mut usize,
  ec: &mut usize,
) -> bool {
  for item in node.opening_element.attributes.iter() {
    let JSXAttributeItem::Attribute(attr) = item else {
      // `{...obj}` is a `v-bind` without a static arg
      return false;
    };
    match attr_kind(attr) {
      AttrKind::Static => {
        if !is_stringifiable_attr(attr_name(attr), ns.ns) {
          return false;
        }
      }
      // `:foo={...}`, `v-html`, `v-text`, directives: all carry an expression
      AttrKind::Dynamic => return false,
    }
  }
  for child in node.children.iter() {
    *nc += 1;
    match child {
      JSXChild::Element(child) => {
        if !child.opening_element.attributes.is_empty() {
          *ec += 1;
        }
        if !walk(
          child,
          NsContext::of(child, ns, context.options),
          context,
          nc,
          ec,
        ) {
          return false;
        }
      }
      JSXChild::Text(_) => {}
      // an expression node bails the whole chunk
      _ => return false,
    }
  }
  true
}

fn stringify_node<'a>(
  child: &JSXChild<'a>,
  context: &TransformContext<'a>,
  parent_ns: NsContext<'a>,
  out: &mut String,
) -> Option<()> {
  match child {
    JSXChild::Element(node) => stringify_element(node, context, parent_ns, out),
    JSXChild::Text(node) => {
      out.push_str(&escape_html(resolve_jsx_text(node)));
      Some(())
    }
    // `walk` already rejected every `{...}`, so this is unreachable in practice
    _ => None,
  }
}

fn stringify_element<'a>(
  node: &JSXElement<'a>,
  context: &TransformContext<'a>,
  parent_ns: NsContext<'a>,
  out: &mut String,
) -> Option<()> {
  let ns = NsContext::of(node, parent_ns, context.options);
  let tag = ns.tag?;
  out.push('<');
  out.push_str(tag);
  for item in node.opening_element.attributes.iter() {
    let JSXAttributeItem::Attribute(attr) = item else {
      return None;
    };
    // `walk` already rejected every dynamic attribute
    if attr_kind(attr) != AttrKind::Static {
      return None;
    }
    out.push(' ');
    out.push_str(attr_name(attr));
    if let Some(JSXAttributeValue::StringLiteral(value)) = &attr.value {
      out.push_str("=\"");
      out.push_str(&escape_html(decode_attr_value(
        value.value.as_str().unwrap_or_default(),
      )));
      out.push('"');
    }
  }
  // upstream appends `context.scopeId` here; this port has no scope id option.
  out.push('>');
  for child in node.children.iter() {
    stringify_node(child, context, ns, out)?;
  }
  if !is_void_tag(tag) {
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
  }
  Some(())
}

#[derive(Clone, Copy, PartialEq)]
enum AttrKind {
  /// `<div class="foo">` / `<div hidden>`: written out verbatim.
  Static,
  /// `<div class={foo}>`, `:foo={1}`, `v-html={...}`, `v-once`, …
  Dynamic,
}

fn attr_name<'a>(attr: &'a JSXAttribute<'a>) -> &'a str {
  match &attr.name {
    JSXAttributeName::Identifier(name) => name.name.as_str(),
    JSXAttributeName::NamespacedName(name) => name.namespace.name.as_str(),
  }
}

fn attr_kind(attr: &JSXAttribute) -> AttrKind {
  let JSXAttributeName::Identifier(name) = &attr.name else {
    // `v-bind:foo` / `v-on:click` / `xlink:href`
    return AttrKind::Dynamic;
  };
  // `get_directive_name` answers "bind" for a name with no `v-` prefix and no
  // event prefix, i.e. for a plain attribute — JSX attributes are `v-bind`
  // sugar, so `<div class="a" />` is `<div v-bind:class="a" />`. Anything else
  // is a real directive or event (`v-once`, `v-cloak`, `onClick`) and bails.
  if get_directive_name(name.name.as_str()) != "bind" {
    return AttrKind::Dynamic;
  }
  // `<div hidden>` is a static boolean attribute, `<div title={x}>` is not
  match &attr.value {
    None | Some(JSXAttributeValue::StringLiteral(_)) => AttrKind::Static,
    _ => AttrKind::Dynamic,
  }
}
