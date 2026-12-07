use std::cell::RefCell;

use common::error::ErrorCodes;
use compiler::{TransformOptions, transform};
use insta::assert_snapshot;

#[test]
fn should_convert_v_text_to_set_text() {
  let code = transform(
    "<div v-text={str.value}></div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { renderEffect as _renderEffect, setText as _setText, template as _template, toDisplayString as _toDisplayString, txt as _txt } from "vue";
  const _t0 = _template("<div> ", 1);
  (() => {
  	const _n0 = _t0();
  	const _x0 = _txt(_n0);
  	_renderEffect(() => _setText(_x0, _toDisplayString(str.value)));
  	return _n0;
  })();
  "#);
}

#[test]
fn work_with_component() {
  let code = transform(
    r#"<Comp v-text={foo} />"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createComponent as _createComponent } from "/vue-jsx/vapor";
  import { toDisplayString as _toDisplayString } from "vue";
  (() => {
  	const _n0 = _createComponent(Comp, { textContent: () => _toDisplayString(foo) }, null, true);
  	return _n0;
  })();
  "#)
}

#[test]
fn should_preserve_constant_component_values() {
  let code = transform(
    r#"<><Comp v-text={1} /><Comp v-text={() => 1} /></>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code.replace('\t', "  "), @r#"
  import { createComponent as _createComponent } from "/vue-jsx/vapor";
  (() => {
    const _n0 = _createComponent(Comp, { textContent: 1 });
    const _n1 = _createComponent(Comp, { textContent: () => () => 1 });
    return [_n0, _n1];
  })();
  "#)
}

#[test]
fn should_set_literal_text_at_runtime_for_raw_text_elements() {
  let code = transform(
    r#"<script v-text={'&<'} />"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code.replace('\t', "  "), @r#"
  import { setText as _setText, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<script> ", 1);
  (() => {
    const _n0 = _t0();
    const _x0 = _txt(_n0);
    _setText(_x0, "&<");
    return _n0;
  })();
  "#)
}

#[test]
fn should_raise_error_and_ignore_children_when_v_text_is_present() {
  let error = RefCell::new(None);
  let code = transform(
    "<Comp v-text={test}>hello</Comp>",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  )
  .code;
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VTextWithChildren.message())
  );
  assert!(code.contains("textContent"));
  assert!(!code.contains("hello"));
}

#[test]
fn should_ignore_children_even_without_an_expression() {
  // `v-text` owns the content either way: the children are dropped before the
  // expression is read, so a missing expression leaves an empty element rather
  // than falling back to rendering them.
  let errors = RefCell::new(vec![]);
  let code = transform(
    "<div v-text>{msg}</div>",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| errors.borrow_mut().push(e)),
      ..Default::default()
    }),
  )
  .code;
  assert_eq!(
    *errors.borrow(),
    vec![
      ErrorCodes::VTextWithChildren.message(),
      ErrorCodes::VTextNoExpression.message(),
    ]
  );
  assert!(code.contains(r#"_template("<div>", 3)"#));
  assert!(!code.contains("_txt"));
  assert!(!code.contains("_setText"));
  assert!(!code.contains("msg"));
}

#[test]
fn should_raise_error_if_has_no_expression() {
  let error = RefCell::new(None);
  transform(
    "<div v-text></div>",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VTextNoExpression.message())
  );
}

#[test]
fn literal_v_text_on_a_table_part_uses_a_text_node() {
  // The parser foster-parents text other than whitespace in front of the
  // table, so a literal cannot be written into the template string.
  let code = transform(
    r#"<table v-text={"hello"}/>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setText as _setText, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<table> ", 1);
  (() => {
  	const _n0 = _t0();
  	const _x0 = _txt(_n0);
  	_setText(_x0, "hello");
  	return _n0;
  })();
  "#);
}

#[test]
fn literal_v_text_outside_a_table_part_stays_inline() {
  let code = transform(
    r#"<div v-text={"hello"}/>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { template as _template } from "vue";
  const _t0 = _template("<div>hello", 3);
  (() => {
  	const _n0 = _t0();
  	return _n0;
  })();
  "#);
}
