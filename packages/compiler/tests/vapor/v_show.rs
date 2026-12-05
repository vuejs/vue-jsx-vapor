use std::cell::RefCell;

use common::error::ErrorCodes;
use compiler::{TransformOptions, transform};
use insta::assert_snapshot;

#[test]
fn basic() {
  let code = transform(
    "<div v-show={foo} />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { applyVShow as _applyVShow, template as _template } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n0 = _t0();
  	_applyVShow(_n0, () => foo);
  	return _n0;
  })();
  "#);
}

#[test]
fn should_raise_error_if_has_no_expression() {
  let error = RefCell::new(None);
  transform(
    "<div v-show />",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VShowNoExpression.message())
  );
}

#[test]
fn static_style_of_a_v_show_element_is_bound_at_runtime() {
  // Hydration restores a hidden v-show from the display the style authors, and
  // it reads that display back off the element: a style folded into the
  // template string never binds, so the server's `display: none` would replace
  // the authored one for good. Binding the style sets `$sty`, which the runtime
  // parses itself.
  let code = transform(
    r#"<div><span style="display: flex" v-show={foo}/></div>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { applyVShow as _applyVShow, child as _child, setStyle as _setStyle, template as _template } from "vue";
  const _t0 = _template("<div><span>", 1);
  (() => {
  	const _n1 = _t0();
  	const _n0 = _child(_n1);
  	_setStyle(_n0, "display: flex");
  	_applyVShow(_n0, () => foo);
  	return _n1;
  })();
  "#);
}

#[test]
fn static_style_without_v_show_stays_folded() {
  let code = transform(
    r#"<div><span style="display: flex"/></div>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { template as _template } from "vue";
  const _t0 = _template("<div><span style=\"display: flex\">", 3);
  (() => {
  	const _n0 = _t0();
  	return _n0;
  })();
  "#);
}

#[test]
fn root_style_of_a_v_show_element_stays_folded() {
  // A root keeps its style in the root's template meta, where the runtime finds
  // it, so there is nothing to bind.
  let code = transform(
    r#"<span style="display: flex" v-show={foo}/>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { applyVShow as _applyVShow, template as _template } from "vue";
  const _t0 = _template("<span style=\"display: flex\">", 1);
  (() => {
  	const _n0 = _t0();
  	_applyVShow(_n0, () => foo);
  	return _n0;
  })();
  "#);
}

#[test]
fn a_bound_style_runs_after_the_v_show() {
  // The runtime re-hides a style patch while the element's v-show is hidden, so
  // the order does not matter here.
  let code = transform(
    r#"<div><span style={style} v-show={foo}/></div>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { applyVShow as _applyVShow, child as _child, renderEffect as _renderEffect, setStyle as _setStyle, template as _template } from "vue";
  const _t0 = _template("<div><span>", 1);
  (() => {
  	const _n1 = _t0();
  	const _n0 = _child(_n1);
  	_applyVShow(_n0, () => foo);
  	_renderEffect(() => _setStyle(_n0, style));
  	return _n1;
  })();
  "#);
}
