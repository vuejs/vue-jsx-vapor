use std::cell::RefCell;

use common::{
  error::ErrorCodes,
  patch_flag::{VaporBlockShape, VaporIfFlags},
};
use compiler::{TransformOptions, transform};
use insta::assert_snapshot;

const SINGLE_ROOT_NO_SCOPE: i32 =
  VaporBlockShape::SingleRoot as i32 | VaporIfFlags::TrueNoScope as i32;

#[test]
fn basic() {
  let code = transform(
    "<div v-if={ok}>{msg}</div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ", 1);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, () => msg);
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn omits_default_single_root_flags_when_branch_needs_scope() {
  let code = transform(
    "<div v-if={ok}>{msg}</div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ", 1);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		const _x2 = _txt(_n2);
  		_setNodes(_x2, () => msg);
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn marks_pure_static_single_root_branch_as_no_scope() {
  let code = transform(
    "<div v-if={ok}>static</div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>static", 3);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 33);
  	return _n0;
  })();
  "#);
  assert!(code.contains(&format!("}}, null, {SINGLE_ROOT_NO_SCOPE})")));
}

#[test]
fn marks_pure_static_multi_root_branch_as_no_scope() {
  let code = transform(
    "<template v-if={ok}><div>one</div><p>two</p></template>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>one</div>", 2);
  const _t1 = _template("<p>two", 2);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		const _n3 = _t1();
  		return [_n2, _n3];
  	}, null, 34);
  	return _n0;
  })();
  "#);

  assert!(code.contains(&format!(
    "}}, null, {})",
    VaporBlockShape::MultiRoot as i32 | VaporIfFlags::TrueNoScope as i32
  )));
}

#[test]
fn does_not_mark_scoped_branches_as_no_scope() {
  let cases = [
    "<div v-if={ok}>{msg}</div>",
    "<div v-if={ok} class={foo}></div>",
    "<div v-if={ok} onClick={foo}></div>",
    "<Comp v-if={ok} />",
    "<div v-if={ok} ref=\"el\"></div>",
    "<template v-if={ok}><div/>{msg}</template>",
  ];

  for source in cases {
    let code = transform(
      source,
      Some(TransformOptions {
        vapor: true,
        ..Default::default()
      }),
    )
    .code;
    assert!(
      !code.contains(&format!(", null, {SINGLE_ROOT_NO_SCOPE})")),
      "{source}"
    );
    assert!(
      !code.contains(&format!(
        ", null, {}",
        VaporBlockShape::MultiRoot as i32 | VaporIfFlags::TrueNoScope as i32
      )),
      "{source}"
    );
  }
}

#[test]
fn packs_once_flag() {
  let code = transform(
    "<div v-if={ok} v-once />",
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
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 49);
  	return _n0;
  })();
  "#);
}

#[test]
fn packs_branch_index() {
  let code = transform(
    "<><div v-if={foo}>foo</div><div v-else>bar</div></>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>foo", 2);
  const _t1 = _template("<div>bar", 2);
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, 357);
  	return _n0;
  })();
  "#);
}

#[test]
fn template() {
  let code = transform(
    "<template v-if={ok}><div/>hello<p v-text={msg}></p></template>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, renderEffect as _renderEffect, setText as _setText, template as _template, toDisplayString as _toDisplayString, txt as _txt } from "vue";
  const _t0 = _template("<div></div>", 2);
  const _t1 = _template("hello", 2);
  const _t2 = _template("<p> ");
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		const _n3 = _t1();
  		const _n4 = _t2();
  		const _x4 = _txt(_n4);
  		_renderEffect(() => _setText(_x4, _toDisplayString(msg)));
  		return [
  			_n2,
  			_n3,
  			_n4
  		];
  	}, null, 2);
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_and_extra_at_root() {
  let code = transform(
    r#"<><div v-if={foo}>foo</div><div v-else-if={bar}>bar</div><div>baz</div></>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>foo", 2);
  const _t1 = _template("<div>bar", 2);
  const _t2 = _template("<div>baz", 2);
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => _createIf(() => bar, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, null, 33), 301);
  	const _n6 = _t2();
  	return [_n0, _n6];
  })();
  "#);
}

#[test]
fn template_v_if_with_v_for() {
  let code = transform(
    r#"<template v-if={arr.length > 0} v-for={(item, index) in arr} key={index}>
      <div>item: { item }</div>
    </template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createFor as _createFor, createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  (() => {
  	const _n0 = _createIf(() => arr.length > 0, () => {
  		const _n2 = _createFor(() => arr, (_for_item0, _for_key0) => {
  			const _n4 = _t0();
  			const _x4 = _txt(_n4);
  			_setNodes(_x4, "item: ", () => _for_item0.value);
  			return _n4;
  		}, (item, index) => index, 72);
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_text() {
  let code = transform(
    r#"<template v-if={foo}>hello</template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("hello", 2);
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 34);
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_single_element() {
  let code = transform(
    r#"<template v-if={foo}><div>hi</div></template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>hi", 2);
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 33);
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_multiple_element() {
  let code = transform(
    r#"<template v-if={foo}><div>hi</div><div>ho</div></template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>hi</div>", 2);
  const _t1 = _template("<div>ho", 2);
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		const _n3 = _t1();
  		return [_n2, _n3];
  	}, null, 34);
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_v_for_inside() {
  let code = transform(
    r#"<template v-if={foo}><div v-for={i in list}/></template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createFor as _createFor, createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>");
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _createFor(() => list, (_for_item0) => {
  			const _n4 = _t0();
  			return _n4;
  		}, void 0, 8);
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_with_key() {
  let code = transform(
    r#"<div v-if={arr.length > 0} key={index}>item: { item }</div>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, createKeyedFragment as _createKeyedFragment, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ", 1);
  (() => {
  	const _n0 = _createIf(() => arr.length > 0, () => {
  		const _n2 = _createKeyedFragment(() => index, () => {
  			const _n4 = _t0();
  			const _x4 = _txt(_n4);
  			_setNodes(_x4, "item: ", () => item);
  			return _n4;
  		});
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_key() {
  let code = transform(
    r#"<template v-if={arr.length > 0} key={index}>
      <div>item: { item }</div>
    </template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createIf as _createIf, createKeyedFragment as _createKeyedFragment, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<div> ");
  (() => {
  	const _n0 = _createIf(() => arr.length > 0, () => {
  		const _n2 = _createKeyedFragment(() => index, () => {
  			const _n4 = _t0();
  			const _x4 = _txt(_n4);
  			_setNodes(_x4, "item: ", () => item);
  			return _n4;
  		});
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn dedupe_same_template() {
  let code = transform(
    "<><div v-if={ok}>hello</div><div v-if={ok}>hello</div></>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>hello", 2);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 33);
  	const _n3 = _createIf(() => ok, () => {
  		const _n5 = _t0();
  		return _n5;
  	}, null, 33);
  	return [_n0, _n3];
  })();
  "#);
}

#[test]
fn component() {
  let code = transform(
    "<Comp v-if={foo} />",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createComponent as _createComponent } from "/vue-jsx/vapor";
  import { createIf as _createIf } from "vue";
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _createComponent(Comp, null, null, true);
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_single_slot_child() {
  let code = transform(
    r#"<template v-if={ok}><slot/></template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, createSlot as _createSlot } from "vue";
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _createSlot();
  		return _n2;
  	});
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_on_slot() {
  let code = transform(
    r#"<slot v-if="ok"></slot>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, createSlot as _createSlot } from "vue";
  (() => {
  	const _n0 = _createIf(() => "ok", () => {
  		const _n2 = _createSlot("default");
  		return _n2;
  	}, null, 17);
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_v_else() {
  let code = transform(
    "<><div v-if={ok}/><p v-else/></>",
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
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, 357);
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_v_if_else() {
  let code = transform(
    "<><div v-if={ok}/><p v-else-if={orNot}/></>",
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
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => _createIf(() => orNot, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, null, 33), 301);
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_v_else_if_v_else() {
  let code = transform(
    "<><div v-if={ok}/><p v-else-if={orNot}/><p v-else-if={false}/><template v-else>fine</template></>",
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
  const _t2 = _template("fine", 2);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => _createIf(() => orNot, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, () => _createIf(() => false, () => {
  		const _n7 = _t1();
  		return _n7;
  	}, () => {
  		const _n10 = _t2();
  		return _n10;
  	}, 121), 557), 301);
  	return _n0;
  })();
  "#);
}

#[test]
fn v_if_v_if_or_v_elses() {
  let code = transform(
    "<div>
      <span v-if={foo}>foo</span>
      <span v-if={bar}>bar</span>
      <span v-else>baz</span>
    </div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, setInsertionState as _setInsertionState, template as _template } from "vue";
  const _t0 = _template("<span>foo", 2);
  const _t1 = _template("<span>bar", 2);
  const _t2 = _template("<span>baz", 2);
  const _t3 = _template("<div>", 1);
  (() => {
  	const _n8 = _t3();
  	_setInsertionState(_n8);
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, null, 33);
  	_setInsertionState(_n8, 1);
  	const _n3 = _createIf(() => bar, () => {
  		const _n5 = _t1();
  		return _n5;
  	}, () => {
  		const _n7 = _t2();
  		return _n7;
  	}, 613);
  	return _n8;
  })();
  "#);
}

#[test]
fn comment_between_branches() {
  let code = transform(
    "<>
      <div v-if={ok}/>
      {/* foo */}
      <p v-else-if={orNot}/>
      {/* bar */}
      <template v-else>fine{/* fine */}</template>
      <div v-text=\"text\" />
    </>",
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
  const _t2 = _template("fine", 2);
  const _t3 = _template("<div>text", 2);
  (() => {
  	const _n0 = _createIf(() => ok, () => {
  		const _n2 = _t0();
  		return _n2;
  	}, () => _createIf(() => orNot, () => {
  		const _n4 = _t1();
  		return _n4;
  	}, () => {
  		const _n7 = _t2();
  		return _n7;
  	}, 613), 301);
  	const _n9 = _t3();
  	return [_n0, _n9];
  })();
  "#);
}

#[test]
fn v_on_with_v_if() {
  let code = transform(
    "<button v-on={{ click: clickEvent }} v-if={true}>w/ v-if</button>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, renderEffect as _renderEffect, setDynamicEvents as _setDynamicEvents, template as _template } from "vue";
  const _t0 = _template("<button>w/ v-if", 1);
  (() => {
  	const _n0 = _createIf(() => true, () => {
  		const _n2 = _t0();
  		_renderEffect(() => _setDynamicEvents(_n2, { click: clickEvent }));
  		return _n2;
  	}, null, 17);
  	return _n0;
  })();
  "#);
}

// The row is claimed by `createFor` itself, so the branch keeps its own shape:
// no flag argument means single-root with an empty false branch.
#[test]
fn v_if_in_template_v_for_keeps_its_branch_shape() {
  let code = transform(
    r#"<template v-for={item in list}>
      <span v-if={item.ok}>
        <span>{item.text}</span>
      </span>
    </template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { child as _child, createFor as _createFor, createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<span><span> ");
  (() => {
  	const _n0 = _createFor(() => list, (_for_item0) => {
  		const _n2 = _createIf(() => _for_item0.value.ok, () => {
  			const _n5 = _t0();
  			const _n4 = _child(_n5);
  			const _x4 = _txt(_n4);
  			_setNodes(_x4, () => _for_item0.value.text);
  			return _n5;
  		});
  		return _n2;
  	}, void 0, 80);
  	return _n0;
  })();
  "#);
}

#[test]
fn template_v_if_with_normal_v_else() {
  let code = transform(
    r#"<><template v-if={foo}><div>hi</div><div>ho</div></template><div v-else/></>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createIf as _createIf, template as _template } from "vue";
  const _t0 = _template("<div>hi</div>", 2);
  const _t1 = _template("<div>ho", 2);
  const _t2 = _template("<div>", 2);
  (() => {
  	const _n0 = _createIf(() => foo, () => {
  		const _n2 = _t0();
  		const _n3 = _t1();
  		return [_n2, _n3];
  	}, () => {
  		const _n5 = _t2();
  		return _n5;
  	}, 358);
  	return _n0;
  })();
  "#);
}

#[test]
fn error_on_v_else_missing_adjacent_v_if() {
  let error = RefCell::new(None);
  transform(
    "<div v-else/>",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VElseNoAdjacentIf.message())
  );
}

#[test]
fn error_on_v_else_if_missing_adjacent_v_if_or_v_else_if() {
  let error = RefCell::new(None);
  transform(
    "<div v-else-if={foo}/>",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VElseNoAdjacentIf.message())
  );
}

// the chain a parent caches must not outlive that parent's children
#[test]
fn error_on_v_else_after_a_closed_sibling_parent() {
  let error = RefCell::new(None);
  transform(
    "<div><div><p v-if={foo}/></div><p v-else/></div>",
    Some(TransformOptions {
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VElseNoAdjacentIf.message())
  );
}

// a ternary child lowers to an `If` operation of its own, but it is not a
// `v-if` directive: a following `v-else` must not attach to it
#[test]
fn error_on_v_else_after_a_ternary_sibling() {
  let error = RefCell::new(None);
  transform(
    "<div>{foo ? <i/> : <b/>}<p v-else/></div>",
    Some(TransformOptions {
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(
    *error.borrow(),
    Some(ErrorCodes::VElseNoAdjacentIf.message())
  );
}

#[test]
fn error_on_v_if_no_expression() {
  let error = RefCell::new(None);
  transform(
    "<div v-if/>",
    Some(TransformOptions {
      vapor: true,
      on_error: Box::new(|e, _| *error.borrow_mut() = Some(e)),
      ..Default::default()
    }),
  );
  assert_eq!(*error.borrow(), Some(ErrorCodes::VIfNoExpression.message()));
}

// upstream: `empty template branch keeps the following sibling` - SSR renders
// an empty branch as a fragment, so hydration needs a range for it
#[test]
fn empty_template_branch_hydrates_as_a_fragment() {
  let code = transform(
    "<div><template v-if={price > 0}>{price}</template><template v-else /><span>after</span></div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createNodes as _createNodes } from "/vue-jsx/vapor";
  import { child as _child, createIf as _createIf, setInsertionState as _setInsertionState, template as _template } from "vue";
  const _t0 = _template("<div><!><span>after", 1);
  (() => {
  	const _n5 = _t0();
  	const _n4 = _child(_n5);
  	_setInsertionState(_n5, _n4);
  	const _n0 = _createIf(() => price > 0, () => {
  		const _n2 = _createNodes(() => price);
  		return _n2;
  	}, () => {
  		return [];
  	}, 266);
  	return _n5;
  })();
  "#);
}

// upstream: `template branch with a lone nested v-if` - SSR renders the nested
// v-if with if anchors, so the branch owns a fragment range too
#[test]
fn template_branch_with_a_lone_nested_v_if_hydrates_as_a_fragment() {
  let code = transform(
    "<div><template v-if={outer}><Comp v-if={inner} /></template><span>after</span></div>",
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { createComponent as _createComponent } from "/vue-jsx/vapor";
  import { child as _child, createIf as _createIf, setInsertionState as _setInsertionState, template as _template } from "vue";
  const _t0 = _template("<div><!><span>after", 1);
  (() => {
  	const _n6 = _t0();
  	const _n5 = _child(_n6);
  	_setInsertionState(_n6, _n5);
  	const _n0 = _createIf(() => outer, () => {
  		const _n2 = _createIf(() => inner, () => {
  			const _n4 = _createComponent(Comp);
  			return _n4;
  		});
  		return _n2;
  	}, null, 2);
  	return _n6;
  })();
  "#);
}

// `v-if` + `else_ifs` × `v-else-if` (+ `v-else`), one `<div>` per branch
fn if_chain(else_ifs: usize, with_else: bool) -> String {
  let mut src = String::from("<div v-if={c0}>0</div>");
  for i in 1..=else_ifs {
    src.push_str(&format!("<div v-else-if={{c{i}}}>{i}</div>"));
  }
  if with_else {
    src.push_str(&format!("<div v-else>{}</div>", else_ifs + 1));
  }
  src
}

fn keyed_index(index: i32) -> i32 {
  (index + 1) << VaporIfFlags::IndexShift as i32
}

#[test]
fn long_if_chain_nests_up_to_the_threshold() {
  // 10 `v-else-if` branches still compile to nested `createIf` calls
  let code = transform(
    &format!("<>{}</>", if_chain(10, true)),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(!code.contains("_createIfChain"), "{code}");
  assert!(code.contains("() => _createIf("), "{code}");
}

#[test]
fn long_if_chain_flattens_past_the_threshold() {
  let code = transform(
    &format!("<>{}</>", if_chain(11, true)),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(code.contains("_createIfChain("), "{code}");
  assert!(!code.contains("_createIf("), "{code}");
  assert!(code.contains("() => c0 ? 0 : c1 ? 1 :"), "{code}");
  assert!(code.contains("c11 ? 11 : 12,"), "{code}");
  assert_snapshot!(code, @r#"
  import { createIfChain as _createIfChain, template as _template } from "vue";
  const _t0 = _template("<div>0", 2);
  const _t1 = _template("<div>1", 2);
  const _t2 = _template("<div>2", 2);
  const _t3 = _template("<div>3", 2);
  const _t4 = _template("<div>4", 2);
  const _t5 = _template("<div>5", 2);
  const _t6 = _template("<div>6", 2);
  const _t7 = _template("<div>7", 2);
  const _t8 = _template("<div>8", 2);
  const _t9 = _template("<div>9", 2);
  const _t10 = _template("<div>10", 2);
  const _t11 = _template("<div>11", 2);
  const _t12 = _template("<div>12", 2);
  (() => {
  	const _n0 = _createIfChain(() => c0 ? 0 : c1 ? 1 : c2 ? 2 : c3 ? 3 : c4 ? 4 : c5 ? 5 : c6 ? 6 : c7 ? 7 : c8 ? 8 : c9 ? 9 : c10 ? 10 : c11 ? 11 : 12, [
  		() => {
  			const _n2 = _t0();
  			return _n2;
  		},
  		() => {
  			const _n4 = _t1();
  			return _n4;
  		},
  		() => {
  			const _n7 = _t2();
  			return _n7;
  		},
  		() => {
  			const _n10 = _t3();
  			return _n10;
  		},
  		() => {
  			const _n13 = _t4();
  			return _n13;
  		},
  		() => {
  			const _n16 = _t5();
  			return _n16;
  		},
  		() => {
  			const _n19 = _t6();
  			return _n19;
  		},
  		() => {
  			const _n22 = _t7();
  			return _n22;
  		},
  		() => {
  			const _n25 = _t8();
  			return _n25;
  		},
  		() => {
  			const _n28 = _t9();
  			return _n28;
  		},
  		() => {
  			const _n31 = _t10();
  			return _n31;
  		},
  		() => {
  			const _n34 = _t11();
  			return _n34;
  		},
  		() => {
  			const _n37 = _t12();
  			return _n37;
  		}
  	], [
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33,
  		33
  	], 3328);
  	return _n0;
  })();
  "#);
}

#[test]
fn long_if_chain_reserves_its_index_range() {
  // 12 `v-if` nodes took indexes 0-11; the chain's 13 keys span 7 indexes
  let code = transform(
    &format!("<>{}</>", if_chain(11, true)),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(
    code.contains(&format!("], {});", keyed_index(12))),
    "{code}"
  );
}

#[test]
fn long_if_chain_keeps_the_numbering_of_the_chains_around_it() {
  // the two short chains keep 0 and 13; the long one is reserved after both
  let code = transform(
    &format!(
      "<><div v-if={{a}}>a</div><div v-else>b</div>{}<div v-if={{z}}>z</div><div v-else>y</div></>",
      if_chain(11, true)
    ),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(
    code.contains(&format!("], {});", keyed_index(14))),
    "{code}"
  );
  assert_eq!(code.matches("_createIfChain(").count(), 1, "{code}");
}

#[test]
fn long_ternary_chain_flattens_past_the_threshold() {
  // nested conditional expressions fold into the same IR shape as `v-else-if`,
  // so they hit the same nested `createIf` depth
  let mut expr = String::from("z");
  for i in (0..=12).rev() {
    expr = format!("c{i} ? <i>{i}</i> : {expr}");
  }
  let code = transform(
    &format!("<div>{{{expr}}}</div>"),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(code.contains("_createIfChain("), "{code}");
  assert!(!code.contains("_createIf("), "{code}");
  assert!(code.contains("c12 ? 12 : 13,"), "{code}");
}

#[test]
fn long_ternary_chain_with_a_static_head_stays_live() {
  // a static test only decides the first branch; every later condition is still
  // reactive, so the selection must not be frozen the way `v-once` would
  let mut expr = String::from("z");
  for i in (0..=12).rev() {
    let test = if i == 0 {
      "false".to_string()
    } else {
      format!("c{i}")
    };
    expr = format!("{test} ? <i>{i}</i> : {expr}");
  }
  let code = transform(
    &format!("<div>{{{expr}}}</div>"),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(
    !code.contains(&format!("], {});", VaporIfFlags::Once as i32)),
    "{code}"
  );
}

#[test]
fn long_if_chain_selects_the_empty_state_without_v_else() {
  let code = transform(
    &format!("<>{}</>", if_chain(11, false)),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  // the selector lands on `blocks.length`, whose branch flags entry is EMPTY
  assert!(code.contains("c11 ? 11 : 12,"), "{code}");
  assert!(code.contains("\t\t0\n\t], "), "{code}");
}

#[test]
fn long_if_chain_omits_default_branch_flags() {
  // a `v-else` branch is described by the last entry too, so it also stays a
  // scoped single root rather than the empty state
  for with_else in [false, true] {
    let mut src = String::from("<><div v-if={c0}>{m0}</div>");
    for i in 1..=11 {
      src.push_str(&format!("<div v-else-if={{c{i}}}>{{m{i}}}</div>"));
    }
    if with_else {
      src.push_str("<div v-else>{mz}</div>");
    }
    src.push_str("</>");
    let code = transform(
      &src,
      Some(TransformOptions {
        vapor: true,
        ..Default::default()
      }),
    )
    .code;

    assert!(code.contains("\n\t], null, "), "{code}");
  }
}

#[test]
fn long_if_chain_v_once_on_the_head_freezes_the_selection() {
  let code = transform(
    &format!(
      "<><div v-if={{c0}} v-once>0</div>{}</>",
      if_chain(11, true).trim_start_matches("<div v-if={c0}>0</div>")
    ),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(
    code.contains(&format!("], {});", VaporIfFlags::Once as i32)),
    "{code}"
  );
}

#[test]
fn long_if_chain_static_condition_keeps_the_selector_live() {
  let code = transform(
    &format!(
      "<><div v-if={{false}}>0</div>{}</>",
      if_chain(11, true).trim_start_matches("<div v-if={c0}>0</div>")
    ),
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;

  assert!(code.contains("() => false ? 0"), "{code}");
  assert!(
    !code.contains(&format!("], {});", VaporIfFlags::Once as i32)),
    "{code}"
  );
}

// The regression #16312 was about: a slot fallback under a `v-if` in a
// `<template v-for>` used to claim the next range in the row, which belongs to
// the fallback itself.
#[test]
fn slot_v_if_in_template_v_for_keeps_its_branch_shape() {
  let code = transform(
    r#"<template v-for={item in list}>
      <slot v-if={item > 0} name="item"><li>fallback {item}</li></slot>
    </template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createFor as _createFor, createIf as _createIf, createSlot as _createSlot, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<li> ");
  (() => {
  	const _n0 = _createFor(() => list, (_for_item0) => {
  		const _n2 = _createIf(() => _for_item0.value > 0, () => {
  			const _n4 = _createSlot("item", null, () => {
  				const _n5 = _t0();
  				const _x5 = _txt(_n5);
  				_setNodes(_x5, "fallback ", () => _for_item0.value);
  				return _n5;
  			});
  			return _n4;
  		});
  		return _n2;
  	}, void 0, 80);
  	return _n0;
  })();
  "#);
}

// The same shape rule for a JSX ternary, which goes through the conditional
// expression path instead of `v-if`.
#[test]
fn ternary_in_template_v_for_keeps_its_branch_shape() {
  let code = transform(
    r#"<template v-for={item in list}>{item.ok ? <li>{item.text}</li> : <b>no</b>}</template>"#,
    Some(TransformOptions {
      vapor: true,
      ..Default::default()
    }),
  )
  .code;
  assert_snapshot!(code, @r#"
  import { setNodes as _setNodes } from "/vue-jsx/vapor";
  import { createFor as _createFor, createIf as _createIf, template as _template, txt as _txt } from "vue";
  const _t0 = _template("<li> ");
  const _t1 = _template("<b>no");
  (() => {
  	const _n0 = _createFor(() => list, (_for_item0) => {
  		const _n2 = _createIf(() => _for_item0.value.ok, () => {
  			const _n4 = _t0();
  			const _x4 = _txt(_n4);
  			_setNodes(_x4, () => _for_item0.value.text);
  			return _n4;
  		}, () => {
  			const _n6 = _t1();
  			return _n6;
  		}, 261);
  		return _n2;
  	}, void 0, 80);
  	return _n0;
  })();
  "#);
}
