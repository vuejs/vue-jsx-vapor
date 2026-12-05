use std::cell::RefCell;

use common::error::ErrorCodes;
use compiler::{TransformOptions, transform};
use insta::assert_snapshot;

#[test]
fn basic() {
  let code = transform(
    "<div v-once>
      { msg }
      <span class={clz} />
    </div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { child as _child, next as _next, setClass as _setClass, template as _template } from "vue";
  const _t0 = _template("<div> <span>", 1);
  (() => {
  	const _n2 = _t0();
  	const _n0 = _child(_n2, true);
  	const _n1 = _next(_n0);
  	_setNodes(_n0, msg);
  	_setClass(_n1, clz);
  	return _n2;
  })();
  "#);
}

#[test]
fn as_root_node() {
  let code = transform(
    "<div id={foo} v-once />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setProp as _setProp, template as _template } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n0 = _t0();
  	_setProp(_n0, "id", foo);
  	return _n0;
  })();
  "#);
}

#[test]
fn on_nested_plain_element() {
  let code = transform(
    "<div><div id={foo} v-once /></div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { child as _child, setProp as _setProp, template as _template } from "vue";
  const _t0 = _template("<div><div>", 1);
  (() => {
  	const _n1 = _t0();
  	const _n0 = _child(_n1);
  	_setProp(_n0, "id", foo);
  	return _n1;
  })();
  "#);
}

#[test]
fn on_component() {
  let code = transform(
    "<div><Comp id={foo} v-once /></div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createComponent as _createComponent } from "/vue-jsx/vapor";
  import { setInsertionState as _setInsertionState, template as _template } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n1 = _t0();
  	_setInsertionState(_n1);
  	const _n0 = _createComponent(Comp, { id: () => foo }, null, null, true);
  	return _n1;
  })();
  "#);
}

#[test]
fn on_slot_outlet() {
  let code = transform(
    r#"<div><slot v-once /></div>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createSlot as _createSlot, setInsertionState as _setInsertionState, template as _template } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n1 = _t0();
  	_setInsertionState(_n1);
  	const _n0 = _createSlot("default", null, null, 2);
  	return _n1;
  })();
  "#)
}

#[test]
fn root_slot_outlet_in_slot_content_should_not_be_marked_as_slot_root() {
  let code = transform(
    r#"<Comp><slot v-once /></Comp>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(code.contains("_createSlot(\"default\", null, null, 6)"));

  assert_snapshot!(code, @r#"
  import { createComponent as _createComponent } from "/vue-jsx/vapor";
  import { createSlot as _createSlot, extend as _extend } from "vue";
  (() => {
  	const _n1 = _createComponent(Comp, null, _extend(() => {
  		const _n0 = _createSlot("default", null, null, 6);
  		return _n0;
  	}, { _: 1 }), true);
  	return _n1;
  })();
  "#);
}

#[test]
fn inside_v_once() {
  let code = transform(
    "<div v-once><div v-once/></div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { template as _template } from "vue";
  const _t0 = _template("<div><div>", 3);
  (() => {
  	const _n0 = _t0();
  	return _n0;
  })();
  "#);
}

#[test]
fn with_v_if() {
  let code = transform(
    "<div v-if={expr} v-once />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>", 3);
  (() => {
  	const _n0 = _createIf(() => expr, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 49);
  	return _n0;
  })();
  "#);
}

#[test]
fn with_v_if_else() {
  let code = transform(
    "<><div v-if={expr} v-once /><p v-else/></>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>", 2);
  const _t1 = _template("<p>", 2);
  (() => {
  	const _n0 = _createIf(() => expr, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, 117);
  	return _n0;
  })();
  "#);
}

#[test]
fn drops_v_once_on_a_v_else_if_branch() {
  let code = transform(
    r#"<><div v-if={a}>{x}</div><div v-else-if={b} v-once>{y}</div></>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  (() => {
  	const _n0 = _createIf(() => a, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, () => x);
  		return _n2;
  	}, () => _createIf(() => b, () => {
  		const _n4 = _t0();
  		const _x4 = _txt(_n4);
  		_setNodes(_x4, () => y);
  		return _n4;
  	}), 269);
  	return _n0;
  })();
  "#);
}

#[test]
fn drops_v_once_on_a_v_else_branch() {
  let code = transform(
    r#"<><div v-if={a}>{x}</div><div v-else v-once>{y}</div></>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  (() => {
  	const _n0 = _createIf(() => a, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, () => x);
  		return _n2;
  	}, () => {
  		const _n4 = _t0();
  		const _x4 = _txt(_n4);
  		_setNodes(_x4, () => y);
  		return _n4;
  	}, 261);
  	return _n0;
  })();
  "#);
}

#[test]
fn keeps_v_once_on_the_head_for_every_branch() {
  let code = transform(
    r#"<><div v-if={a} v-once>{x}</div><div v-else-if={b}>{y}</div></>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  (() => {
  	const _n0 = _createIf(() => a, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, x);
  		return _n2;
  	}, () => _createIf(() => b, () => {
  		const _n4 = _t0();
  		const _x4 = _txt(_n4);
  		_setNodes(_x4, y);
  		return _n4;
  	}, null, 17), 29);
  	return _n0;
  })();
  "#);
}

#[test]
fn keeps_an_inherited_v_once_for_every_branch() {
  let code = transform(
    r#"<section v-once><div v-if={a}>{x}</div><div v-else-if={b}>{y}</div></section>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, setInsertionState as _setInsertionState, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  const _t1 = _template("<section>", 1);
  (() => {
  	const _n5 = _t1();
  	_setInsertionState(_n5);
  	const _n0 = _createIf(() => a, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, x);
  		return _n2;
  	}, () => _createIf(() => b, () => {
  		const _n4 = _t0();
  		const _x4 = _txt(_n4);
  		_setNodes(_x4, y);
  		return _n4;
  	}, null, 17), 29);
  	return _n5;
  })();
  "#);
}

#[test]
fn does_not_inherit_v_once_through_a_component() {
  let code = transform(
    r#"<Comp v-once><div v-if={a}>{x}</div><div v-else-if={b}>{y}</div></Comp>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes, createComponent as _createComponent } from "/vue-jsx/vapor";
  import { createIf as _createIf, extend as _extend, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  (() => {
  	const _n6 = _createComponent(Comp, null, _extend(() => {
  		const _n0 = _createIf(() => a, () => {
  			const _n2 = _t0();
  			const _x2 = _txt(_n2);
  			_setNodes(_x2, () => x);
  			return _n2;
  		}, () => _createIf(() => b, () => {
  			const _n4 = _t0();
  			const _x4 = _txt(_n4);
  			_setNodes(_x4, () => y);
  			return _n4;
  		}, null, 129), 397);
  		return _n0;
  	}, { _: 1 }), true, true);
  	return _n6;
  })();
  "#);
}

#[test]
fn long_chain_drops_v_once_on_a_branch() {
  // a chain is frozen only by `v-once` on its head, like vdom: `v-once` on a
  // branch is dropped, so that branch's content stays reactive
  let chain = |once_pos: usize| {
    let mut src = String::from("<>");
    for i in 0..=11 {
      let dir = if i == 0 { "v-if" } else { "v-else-if" };
      let once = if i == once_pos { " v-once" } else { "" };
      src.push_str(&format!("<p {dir}={{c{i}}}{once}>{{m}}</p>"));
    }
    src.push_str("</>");
    src
  };

  let code = transform(
    &chain(5),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert!(code.contains("_createIfChain("), "{code}");
  assert_eq!(code.matches(", () => m)").count(), 12, "{code}");
  assert!(!code.contains(", m)"), "{code}");

  let code = transform(
    &chain(0),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_eq!(code.matches(", m)").count(), 12, "{code}");
  assert!(code.contains("], null, 16)"), "{code}");
}

#[test]
fn with_conditional_expression() {
  let code = transform(
    "<div v-once>{ok? <span>{msg}</span> : <div>fail</div> }</div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, setInsertionState as _setInsertionState, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<span> ");
  const _t1 = _template("<div>fail", 2);
  const _t2 = _template("<div>", 1);
  (() => {
  	const _n5 = _t2();
  	_setInsertionState(_n5);
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, msg);
  		return _n2;
  	}, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, 85);
  	return _n5;
  })();
  "#);
}

#[test]
fn with_v_for() {
  let code = transform(
    "<div v-for={i in list} v-once />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createFor as _createFor, template as _template } from "vue";
  const _t0 = _template("<div>");
  (() => {
  	const _n0 = _createFor(() => list, (_for_item0) => {
  		const _n2 = _t0();
  		return _n2;
  	}, void 0, 12);
  	return _n0;
  })();
  "#);
}

#[test]
fn execution_order() {
  let code = transform(
    "<div>
      <span v-once>{ foo }</span>
      { bar }<br/>
      { baz }
      <div foo={true}>{foo}</div>
    </div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { child as _child, next as _next, nthChild as _nthChild, setProp as _setProp, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div><span> </span> <br> <div> ", 1);
  (() => {
  	const _n4 = _t0();
  	const _n0 = _child(_n4);
  	const _n1 = _next(_n0, true);
  	const _n2 = _nthChild(_n4, 3, true);
  	const _n3 = _next(_n2);
  	const _x0 = _txt(_n0);
  	_setNodes(_x0, foo);
  	_setNodes(_n1, () => bar);
  	_setNodes(_n2, () => baz);
  	_setProp(_n3, "foo", true);
  	const _x3 = _txt(_n3);
  	_setNodes(_x3, () => foo);
  	return _n4;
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
fn with_v_show() {
  let code = transform(
    "<div v-show={show} v-once />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert!(code.contains("_withOnce(() => _applyVShow(_n0, () => show))"));
  // the helper creates its own effect; none should be emitted by the compiler
  assert!(!code.contains("renderEffect"));
  assert_snapshot!(code, @r#"
  import { applyVShow as _applyVShow, template as _template, withOnce as _withOnce } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n0 = _t0();
  	_withOnce(() => _applyVShow(_n0, () => show));
  	return _n0;
  })();
  "#);
}

#[test]
fn with_v_model() {
  let code = transform(
    "<input v-model={text} v-once />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert!(code.contains("_withOnce(() => _applyTextModel("));
  assert_snapshot!(code, @r#"
  import { applyTextModel as _applyTextModel, template as _template, withOnce as _withOnce } from "vue";
  const _t0 = _template("<input>", 1);
  (() => {
  	const _n0 = _t0();
  	_withOnce(() => _applyTextModel(_n0, () => text, (_value) => text = _value));
  	return _n0;
  })();
  "#);
}

#[test]
fn with_custom_directive() {
  let code = transform(
    "<div v-dir={val} v-once />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert!(code.contains("_withOnce(() => _withVaporDirectives("));
  assert_snapshot!(code, @r#"
  import { resolveDirective as _resolveDirective, template as _template, withOnce as _withOnce, withVaporDirectives as _withVaporDirectives } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _directive_dir = _resolveDirective("dir");
  	const _n0 = _t0();
  	_withOnce(() => _withVaporDirectives(_n0, [[_directive_dir, () => val]]));
  	return _n0;
  })();
  "#);
}

#[test]
fn directives_outside_v_once_are_not_wrapped() {
  let code = transform(
    "<><div v-show={show} v-dir={val} /><div v-once /></>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert!(!code.contains("withOnce"));
  assert_snapshot!(code, @r#"
  import { applyVShow as _applyVShow, resolveDirective as _resolveDirective, template as _template, withVaporDirectives as _withVaporDirectives } from "vue";
  const _t0 = _template("<div>");
  const _t1 = _template("<div>", 2);
  (() => {
  	const _directive_dir = _resolveDirective("dir");
  	const _n0 = _t0();
  	const _n1 = _t1();
  	_applyVShow(_n0, () => show);
  	_withVaporDirectives(_n0, [[_directive_dir, () => val]]);
  	return [_n0, _n1];
  })();
  "#);
}

#[test]
fn component_slot_content_keeps_its_effects() {
  let code = transform(
    "<Comp v-once id={foo} v-slot={({ n })}>{ n }{ msg }</Comp>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  // The component itself is once, but its slot content is executed by the child
  // on its own updates, so it keeps its reactive getters instead of being
  // frozen into the once ambient.
  assert!(code.contains("_createNodes(() => _slotProps0.n, () => msg)"));
  assert!(!code.contains("_withOnce"));
  assert_snapshot!(code, @r#"
  import { createNodes as _createNodes, createComponent as _createComponent } from "/vue-jsx/vapor";
  import { extend as _extend } from "vue";
  (() => {
  	const _n2 = _createComponent(Comp, { id: () => foo }, _extend((_slotProps0) => {
  		const _n0 = _createNodes(() => _slotProps0.n, () => msg);
  		return _n0;
  	}, { _: 1 }), true, true);
  	return _n2;
  })();
  "#);
}

#[test]
fn spread_props_are_frozen() {
  let code = transform(
    "<div v-once {...props} />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  // A spread is applied once, like every other binding in a `v-once` region:
  // it must not keep a render effect of its own.
  assert!(!code.contains("_renderEffect"));
  assert_snapshot!(code, @r#"
  import { setDynamicProps as _setDynamicProps, template as _template } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n0 = _t0();
  	_setDynamicProps(_n0, [props]);
  	return _n0;
  })();
  "#);
}

#[test]
fn spread_props_stay_reactive_without_v_once() {
  // Outside `v-once` a spread still tracks: only the once region freezes it.
  let code = transform(
    "<div {...props} />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { renderEffect as _renderEffect, setDynamicProps as _setDynamicProps, template as _template } from "vue";
  const _t0 = _template("<div>", 1);
  (() => {
  	const _n0 = _t0();
  	_renderEffect(() => _setDynamicProps(_n0, [props]));
  	return _n0;
  })();
  "#);
}
