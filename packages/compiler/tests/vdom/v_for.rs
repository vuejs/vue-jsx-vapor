use compiler::transform;
use insta::assert_snapshot;

#[test]
fn number_expression() {
  let code = transform(r#"<span v-for={index in 5}>{index}</span>"#, None).code;
  assert_snapshot!(code, @r#"
  import { normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(), _createElementBlock(_Fragment, null, _renderList(5, (index) => _createElementVNode("span", null, [_normalizeVNode(() => index)])), 64);
  "#);
}

#[test]
fn value() {
  let code = transform(r#"<span v-for={(item) in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn object_de_structured_value() {
  let code = transform(r#"<span v-for={({ id, value }) in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, ({ id, value }) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn array_de_structured_value() {
  let code = transform(r#"<span v-for={([ id, value ]) in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, ([ id, value ]) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn value_and_key() {
  let code = transform(r#"<span v-for={(item, key) in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item, key) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn value_and_key_and_index() {
  let code = transform(r#"<span v-for={(item, key, index) in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item, key, index) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn unbracketed_value() {
  let code = transform(r#"<span v-for={item in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn source_containing_string_expression_with_spaces() {
  let code = transform(r#"<span v-for={item in state ['my items']} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(state["my items"], (item) => (_openBlock(), _createElementBlock("span"))), 256);
  "#);
}

#[test]
fn missing_expression() {
  let code = transform(r#"<span v-for={item in items} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock("span"))), 256);
  "#)
}

#[test]
fn v_for_source_with_complex_expression() {
  let code = transform(r#"<span v-for={i in list.concat([foo])} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(list.concat([foo]), (i) => (_openBlock(), _createElementBlock("span"))), 256);
  "#)
}

#[test]
fn should_not_prefix_v_for_aliases() {
  let code = transform(
    r#"<span v-for={(i, j, k) in list}>{ i + j + k }{ l }</span>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(list, (i, j, k) => (_openBlock(), _createElementBlock("span", null, [_normalizeVNode(() => i + j + k), _normalizeVNode(() => l)]))), 256);
  "#)
}

#[test]
fn nested_v_for() {
  let code = transform(
    r#"<div v-for={i in list}>
      <div v-for={i in list}>{ i + j }</div>{ i }
    </div>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(list, (i) => (_openBlock(), _createElementBlock("div", null, [(_openBlock(true), _createElementBlock(_Fragment, null, _renderList(list, (i) => (_openBlock(), _createElementBlock("div", null, [_normalizeVNode(() => i + j)]))), 256)), _normalizeVNode(() => i)]))), 256);
  "#)
}

#[test]
fn v_for_aliases_with_complex_expressions() {
  let code = transform(
    r#"<div v-for={({ foo:foo = bar, baz: [qux = quux] }) in list}>
      { foo + bar + baz + qux + quux }
    </div>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(list, ({ foo:foo = bar, baz: [qux = quux] }) => (_openBlock(), _createElementBlock("div", null, [_normalizeVNode(() => foo + bar + baz + qux + quux)]))), 256);
  "#)
}

#[test]
fn element_v_for_key_expression_prefixing() {
  let code = transform(
    r#"<div v-for={item in items} key={itemKey(item)}>test</div>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock("div", { key: itemKey(item) }, "test"))), 128);
  "#)
}

#[test]
fn element_v_for_key_expression_prefixing_on_simple_expression() {
  let code = transform(
    r#"<div v-for={item in items} key={itemKey}>test</div>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock("div", { key: itemKey }, "test"))), 128);
  "#)
}

#[test]
fn template_v_for_key_expression_prefixing() {
  let code = transform(
    r#"<template v-for={item in items} key={itemKey(item)}>test</template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  (() => {
  	const _cache = _createVNodeCache("c2c8427c");
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, { key: itemKey(item) }, [_cache[0] || (_cache[0] = _normalizeVNode("test", -1))], 64))), 128);
  })();
  "#)
}

#[test]
fn template_v_for_key_expression_prefixing_on_simple_expression() {
  let code = transform(
    r#"<template v-for={item in items} key={itemKey}>test</template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  (() => {
  	const _cache = _createVNodeCache("c2c8427c");
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, { key: itemKey }, [_cache[0] || (_cache[0] = _normalizeVNode("test", -1))], 64))), 128);
  })();
  "#)
}

#[test]
fn template_v_for_key_no_prefixing_on_attribute_key() {
  let code = transform(
    r#"<template v-for={item in items} key="key">test</template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  (() => {
  	const _cache = _createVNodeCache("c2c8427c");
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, { key: "key" }, [_cache[0] || (_cache[0] = _normalizeVNode("test", -1))], 64))), 128);
  })();
  "#)
}

#[test]
fn template_v_for_with_multiple_children() {
  let code = transform(
    r#"<template v-for={item in items}>hello<span/></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  (() => {
  	const _cache = _createVNodeCache("c2c8427c");
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, null, [..._cache[0] || (_cache[0] = [_normalizeVNode("hello", -1), _createElementVNode("span", null, null, -1)])], 64))), 256);
  })();
  "#)
}

#[test]
fn template_v_for_with_slotlet() {
  let code = transform(
    r#"<template v-for={item in items} key={item.id}><slot/></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList, renderSlot as _renderSlot, useSlots as _useSlots } from "vue";
  (() => {
  	const _slots = _useSlots();
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, { key: item.id }, [_renderSlot(_slots, "default")], 64))), 128);
  })();
  "#)
}

#[test]
fn template_v_for_with_slot() {
  let code = transform(
    r#"<template v-for={item in items}><slot /></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList, renderSlot as _renderSlot, useSlots as _useSlots } from "vue";
  (() => {
  	const _slots = _useSlots();
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, null, [_renderSlot(_slots, "default")], 64))), 256);
  })();
  "#)
}

#[test]
fn template_v_for_key_injection_with_single_child() {
  let code = transform(
    r#"<template v-for={item in items} key={item.id}><span id={item.id} /></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  const _hoisted_1 = ["id"];
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, { key: item.id }, [_createElementVNode("span", { id: item.id }, null, 8, _hoisted_1)], 64))), 128);
  "#)
}

#[test]
fn v_for_on_slotlet() {
  let code = transform(r#"<slot v-for={item in items}></slot>"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList, renderSlot as _renderSlot, useSlots as _useSlots } from "vue";
  (() => {
  	const _slots = _useSlots();
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => _renderSlot(_slots, "default")), 256);
  })();
  "#)
}

#[test]
fn keyed_v_for() {
  let code = transform(r#"<span v-for={(item) in items} key={item} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock("span", { key: item }))), 128);
  "#)
}

#[test]
fn keyed_template_v_for() {
  let code = transform(
    r#"<template v-for={item in items} key={item}>hello<span/></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  (() => {
  	const _cache = _createVNodeCache("c2c8427c");
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(items, (item) => (_openBlock(), _createElementBlock(_Fragment, { key: item }, [..._cache[0] || (_cache[0] = [_normalizeVNode("hello", -1), _createElementVNode("span", null, null, -1)])], 64))), 128);
  })();
  "#)
}

#[test]
fn v_if_with_v_for() {
  let code = transform(r#"<div v-if={ok} v-for={i in list} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  ok ? (_openBlock(true), _createElementBlock(_Fragment, { key: 0 }, _renderList(list, (i) => (_openBlock(), _createElementBlock("div"))), 256)) : _createCommentVNode("", true);
  "#)
}

#[test]
fn v_if_with_v_for_on_template() {
  let code = transform(r#"<template v-if={ok} v-for={i in list} />"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(), _createElementBlock(_Fragment, null, ok ? (_openBlock(true), _createElementBlock(_Fragment, { key: 0 }, _renderList(list, (i) => (_openBlock(), _createElementBlock(_Fragment))), 256)) : _createCommentVNode("", true));
  "#)
}

#[test]
fn v_for_on_element_with_custom_directive() {
  let code = transform(r#"<div v-for={i in list} v-foo/>"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList, resolveDirective as _resolveDirective, withDirectives as _withDirectives } from "vue";
  (() => {
  	const _directive_foo = _resolveDirective("foo");
  	return _openBlock(true), _createElementBlock(_Fragment, null, _renderList(list, (i) => _withDirectives((_openBlock(), _createElementBlock("div", null, null, 512)), [[_directive_foo]])), 256);
  })();
  "#)
}

#[test]
fn template_v_for_key_with_key_on_div() {
  let code = transform(r#"<div v-for={key in keys} key={key}>test</div>"#, None).code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(true), _createElementBlock(_Fragment, null, _renderList(keys, (key) => (_openBlock(), _createElementBlock("div", { key }, "test"))), 128);
  "#)
}

#[test]
fn stable_v_for_lifecycle_clears_static_ref_arrays_on_branch_removal() {
  let code = transform(
    r#"<template v-if={show}><div v-for={i in 3} key={i} ref={items} /></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(), _createElementBlock(_Fragment, null, show ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [(_openBlock(), _createElementBlock(_Fragment, null, _renderList(3, (i) => _createElementVNode("div", {
  	key: i,
  	ref_for: true,
  	ref: items
  }, null, 512)), 64))], 64)) : _createCommentVNode("", true));
  "#)
}

#[test]
fn stable_v_for_lifecycle_alls_setup_const_function_refs_with_null_on_branch_removal() {
  let code = transform(
    r#"<template v-if={show}><div v-for={i in 1} ref={setRef} /></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(), _createElementBlock(_Fragment, null, show ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [(_openBlock(), _createElementBlock(_Fragment, null, _renderList(1, (i) => _createElementVNode("div", {
  	ref_for: true,
  	ref: setRef
  }, null, 512)), 64))], 64)) : _createCommentVNode("", true));
  "#)
}

#[test]
fn stable_v_for_lifecycle_calls_directive_unmounted_hooks_on_branch_removal() {
  let code = transform(
    r#"<template v-if={show}><div v-for={i in 1} v-dir /></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList, resolveDirective as _resolveDirective, withDirectives as _withDirectives } from "vue";
  (() => {
  	const _directive_dir = _resolveDirective("dir");
  	return _openBlock(), _createElementBlock(_Fragment, null, show ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [(_openBlock(), _createElementBlock(_Fragment, null, _renderList(1, (i) => _withDirectives(_createElementVNode("div", null, null, 512), [[_directive_dir]])), 64))], 64)) : _createCommentVNode("", true));
  })();
  "#)
}

#[test]
fn stable_v_for_lifecycle_calls_vnode_unmounted_hooks_on_branch_removal() {
  let code = transform(
    r#"<template v-if={show}><div v-for={i in 1} onVnodeUnmounted={onVnodeUnmounted} /></template>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { Fragment as _Fragment, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  const _hoisted_1 = ["onVnodeUnmounted"];
  _openBlock(), _createElementBlock(_Fragment, null, show ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [(_openBlock(), _createElementBlock(_Fragment, null, _renderList(1, (i) => _createElementVNode("div", { onVnodeUnmounted }, null, 8, _hoisted_1)), 64))], 64)) : _createCommentVNode("", true));
  "#)
}

#[test]
fn stable_v_for_lifecycle_runs_directive_before_update_before_child_updates() {
  let code = transform(r#"<div v-for={i in 1} v-dir>{ value }</div>"#, None).code;
  assert_snapshot!(code, @r#"
  import { normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, openBlock as _openBlock, renderList as _renderList, resolveDirective as _resolveDirective, withDirectives as _withDirectives } from "vue";
  (() => {
  	const _directive_dir = _resolveDirective("dir");
  	return _openBlock(), _createElementBlock(_Fragment, null, _renderList(1, (i) => _withDirectives((_openBlock(), _createElementBlock("div", null, [_normalizeVNode(() => value)])), [[_directive_dir]])), 64);
  })();
  "#)
}

#[test]
fn stable_v_for_lifecycle_runs_vnode_before_update_before_nested_child_updates() {
  let code = transform(
    r#"<div v-for={i in 1} onVnodeBeforeUpdate={onVnodeBeforeUpdate}><span>{ value }</span></div>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { normalizeVNode as _normalizeVNode } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  const _hoisted_1 = ["onVnodeBeforeUpdate"];
  _openBlock(), _createElementBlock(_Fragment, null, _renderList(1, (i) => (_openBlock(), _createElementBlock("div", { onVnodeBeforeUpdate }, [_createElementVNode("span", null, [_normalizeVNode(() => value)])], 8, _hoisted_1))), 64);
  "#)
}

mod error {
  use common::error::ErrorCodes;
  use compiler::{TransformOptions, transform};
  use std::cell::RefCell;

  #[test]
  fn missing_expression() {
    let error = RefCell::new(None);
    transform(
      r#"<span v-for />"#,
      Some(TransformOptions {
        on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
        ..Default::default()
      }),
    )
    .code;
    assert_eq!(
      *error.borrow(),
      Some(ErrorCodes::VForNoExpression.message())
    );
  }

  #[test]
  fn empty_expression() {
    let error = RefCell::new(None);
    transform(
      r#"<span v-for="" />"#,
      Some(TransformOptions {
        on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
        ..Default::default()
      }),
    )
    .code;
    assert_eq!(
      *error.borrow(),
      Some(ErrorCodes::VForMalformedExpression.message())
    );
  }

  #[test]
  fn invalid_expression() {
    let error = RefCell::new(None);
    transform(
      r#"<span v-for={items} />"#,
      Some(TransformOptions {
        on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
        ..Default::default()
      }),
    )
    .code;
    assert_eq!(
      *error.borrow(),
      Some(ErrorCodes::VForMalformedExpression.message())
    );
  }

  // `v-for={}` is a JSX empty expression container, which holds no expression
  // at all; resolving it used to abort the compiler.
  #[test]
  fn empty_expression_container() {
    let errors = RefCell::new(Vec::new());
    transform(
      r#"<span v-for={} />"#,
      Some(TransformOptions {
        on_error: Box::new(|e, _| errors.borrow_mut().push(e)),
        ..Default::default()
      }),
    );
    assert!(
      errors
        .borrow()
        .contains(&ErrorCodes::VForMalformedExpression.message())
    );
  }
}

// an empty expression container carries no expression at all, so it has to be
// treated as absent rather than resolved to `null`
#[test]
fn v_memo_with_an_empty_expression_container_is_ignored() {
  let memo = |memo: &str| transform(&format!("<div v-for={{i in list}}{memo} />"), None).code;
  assert_eq!(memo(" v-memo={}"), memo(""));
}

#[test]
fn key_with_an_empty_expression_container_is_ignored() {
  let key = |key: &str| transform(&format!("<div v-for={{i in list}}{key} />"), None).code;
  assert_eq!(key(" key={}"), key(""));
}

// #15894: a stable v-for demotes its child to a plain vnode unless the child
// reports `is_block_required`. <svg> / <math> / <foreignObject> have to stay
// blocks even then, otherwise updates inside them lose the isSVG flag.
#[test]
fn svg_stays_a_block_in_a_stable_v_for() {
  let code = transform(
    r#"<svg v-for={i in 2} key={i}><path class={{ on: i === active }} /></svg>"#,
    None,
  )
  .code;
  assert_snapshot!(code, @r#"
  import { normalizeClass as _normalizeClass } from "/vue-jsx/vdom";
  import { Fragment as _Fragment, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock, renderList as _renderList } from "vue";
  _openBlock(), _createElementBlock(_Fragment, null, _renderList(2, (i) => (_openBlock(), _createElementBlock("svg", { key: i }, [_createElementVNode("path", { class: _normalizeClass({ on: i === active }) }, null, 2)]))), 64);
  "#);
}
