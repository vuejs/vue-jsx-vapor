use common::options::TransformOptions;
use compiler_rs::transform;
use insta::assert_snapshot;

/// Mirrors upstream `StringifyThresholds`.
const ELEMENT_WITH_BINDING_COUNT: usize = 5;
const NODE_COUNT: usize = 20;

fn compile(src: &str) -> String {
  transform(
    src,
    Some(TransformOptions {
      interop: true,
      ..Default::default()
    }),
  )
  .code
}

fn repeat(code: &str, n: usize) -> String {
  code.repeat(n)
}

/// Collects every `_createStaticVNode("<html>", <count>)` call as
/// `(decoded html, node count)` so assertions can be written against plain
/// HTML instead of the escaped string literal in the generated code.
fn static_chunks(code: &str) -> Vec<(String, usize)> {
  const CALLEE: &str = "_createStaticVNode(\"";
  let mut chunks = vec![];
  let mut rest = code;
  while let Some(start) = rest.find(CALLEE) {
    let mut chars = rest[start + CALLEE.len()..].char_indices();
    let mut content = String::new();
    let mut end = 0;
    while let Some((index, c)) = chars.next() {
      match c {
        '\\' => {
          let Some((_, escaped)) = chars.next() else {
            break;
          };
          content.push(match escaped {
            'n' => '\n',
            't' => '\t',
            other => other,
          });
        }
        '"' => {
          end = index;
          break;
        }
        other => content.push(other),
      }
    }
    let count = rest[start + CALLEE.len() + end + 1..]
      .split_once(',')
      .and_then(|(_, rest)| {
        rest
          .trim_start()
          .split(|c: char| !c.is_ascii_digit())
          .next()
          .and_then(|count| count.parse().ok())
      })
      .unwrap_or_default();
    chunks.push((content, count));
    rest = &rest[start + CALLEE.len() + end + 1..];
  }
  chunks
}

/// The single static chunk a test expects, asserting there is exactly one.
fn single_chunk(code: &str) -> (String, usize) {
  let chunks = static_chunks(code);
  assert_eq!(chunks.len(), 1, "expected exactly one chunk: {code}");
  chunks.into_iter().next().unwrap()
}

#[test]
fn should_bail_on_non_eligible_static_trees() {
  // too few nodes and too few bound elements: keep the plain cached array
  let code = compile(r#"<div><div><div>hello</div><div>hello</div></div></div>"#);
  assert!(static_chunks(&code).is_empty(), "{code}");
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache } from "/vue-jsx-vapor/vdom";
  import { createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, openBlock as _openBlock } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createElementBlock("div", null, [_cache[0] || (_cache[0] = _createElementVNode("div", null, [_createElementVNode("div", null, "hello"), _createElementVNode("div", null, "hello")], -1))]);
  })();
  "#);
}

#[test]
fn should_work_on_eligible_content_elements_with_binding() {
  let code = compile(&format!(
    r#"<div><div>{}</div></div>"#,
    repeat(r#"<span class="foo"/>"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    format!(
      r#"<div>{}</div>"#,
      repeat(r#"<span class="foo"></span>"#, ELEMENT_WITH_BINDING_COUNT)
    )
  );
  assert_eq!(count, 1);
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache } from "/vue-jsx-vapor/vdom";
  import { createElementBlock as _createElementBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createElementBlock("div", null, [_cache[0] || (_cache[0] = _createStaticVNode("<div><span class=\"foo\"></span><span class=\"foo\"></span><span class=\"foo\"></span><span class=\"foo\"></span><span class=\"foo\"></span></div>", 1))]);
  })();
  "#);
}

#[test]
fn should_work_on_eligible_content_elements() {
  let code = compile(&format!(
    r#"<div><div>{}</div></div>"#,
    repeat(r#"<span/>"#, NODE_COUNT)
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    format!("<div>{}</div>", repeat("<span></span>", NODE_COUNT))
  );
  assert_eq!(count, 1);
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache } from "/vue-jsx-vapor/vdom";
  import { createElementBlock as _createElementBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createElementBlock("div", null, [_cache[0] || (_cache[0] = _createStaticVNode("<div><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span></div>", 1))]);
  })();
  "#);
}

#[test]
fn should_work_for_multiple_adjacent_nodes() {
  let code = compile(&format!(
    r#"<div>{}</div>"#,
    repeat(r#"<span class="foo"/>"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    repeat(r#"<span class="foo"></span>"#, ELEMENT_WITH_BINDING_COUNT)
  );
  assert_eq!(count, ELEMENT_WITH_BINDING_COUNT);
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache } from "/vue-jsx-vapor/vdom";
  import { createElementBlock as _createElementBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createElementBlock("div", null, [..._cache[0] || (_cache[0] = [_createStaticVNode("<span class=\"foo\"></span><span class=\"foo\"></span><span class=\"foo\"></span><span class=\"foo\"></span><span class=\"foo\"></span>", 5)])]);
  })();
  "#);
}

#[test]
fn should_not_emit_a_valueless_directive_as_an_attribute() {
  // `v-cloak` / `v-once` carry no value, so a naive "no value means a static
  // boolean attribute" rule would serialize the directive into the HTML.
  let code = compile(&format!(
    r#"<div>{}</div>"#,
    repeat(r#"<span v-cloak>text</span>"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  assert!(static_chunks(&code).is_empty(), "{code}");
}

#[test]
fn should_bail_on_any_expression() {
  // Only fully static markup is stringified: a single `{...}` anywhere in the
  // tree drops the whole chunk, so it falls back to plain vnodes. Every case
  // below is repeated enough to clear the threshold on its own.
  let cases: [(&str, usize); 8] = [
    (
      r#"<span class={'a'}>text</span>"#,
      ELEMENT_WITH_BINDING_COUNT,
    ),
    (
      r#"<span class={['a', 'b']}>text</span>"#,
      ELEMENT_WITH_BINDING_COUNT,
    ),
    (
      r#"<span style={{ color: 'red' }}>text</span>"#,
      ELEMENT_WITH_BINDING_COUNT,
    ),
    (
      r#"<span tabindex={1}>text</span>"#,
      ELEMENT_WITH_BINDING_COUNT,
    ),
    (
      r#"<span disabled={false}>text</span>"#,
      ELEMENT_WITH_BINDING_COUNT,
    ),
    (
      r#"<span v-html={'<b>x</b>'}>text</span>"#,
      ELEMENT_WITH_BINDING_COUNT,
    ),
    (r#"<span v-text={'x'}></span>"#, ELEMENT_WITH_BINDING_COUNT),
    (r#"<span>{1}</span>"#, NODE_COUNT),
  ];
  for (unit, count) in cases {
    let code = compile(&format!(r#"<div>{}</div>"#, repeat(unit, count)));
    assert!(
      static_chunks(&code).is_empty(),
      "`{unit}` should not be stringified: {code}"
    );
  }
}

#[test]
fn escape() {
  let code = compile(&format!(
    r#"<div><div>{}</div></div>"#,
    repeat(
      r#"<span class="foo>ar">1 &lt; &amp;</span><span>&amp;</span>"#,
      ELEMENT_WITH_BINDING_COUNT
    )
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    format!(
      "<div>{}</div>",
      repeat(
        r#"<span class="foo&gt;ar">1 &lt; &amp;</span><span>&amp;</span>"#,
        ELEMENT_WITH_BINDING_COUNT
      )
    )
  );
  assert_eq!(count, 1);
}

#[test]
fn should_bail_on_non_attribute_bindings() {
  // `indeterminate` is not a known attribute: it may be routed to a DOM
  // property at runtime, so the chunk cannot be turned into HTML.
  for src in [
    format!(
      r#"<div><div><input indeterminate/>{}</div></div>"#,
      repeat(
        r#"<span class="foo">foo</span>"#,
        ELEMENT_WITH_BINDING_COUNT
      )
    ),
    format!(
      r#"<div><div><input indeterminate={{true}}/>{}</div></div>"#,
      repeat(
        r#"<span class="foo">foo</span>"#,
        ELEMENT_WITH_BINDING_COUNT
      )
    ),
    format!(
      r#"<div><div>{}<input indeterminate/></div></div>"#,
      repeat(
        r#"<span class="foo">foo</span>"#,
        ELEMENT_WITH_BINDING_COUNT
      )
    ),
    format!(
      r#"<div><div>{}<input indeterminate={{true}}/></div></div>"#,
      repeat(
        r#"<span class="foo">foo</span>"#,
        ELEMENT_WITH_BINDING_COUNT
      )
    ),
  ] {
    let code = compile(&src);
    assert!(static_chunks(&code).is_empty(), "{src}\n{code}");
  }
}

#[test]
fn should_bail_on_tags_that_has_placement_constraints() {
  let code = compile(&format!(
    r#"<table><tbody>{}</tbody></table>"#,
    repeat(
      r#"<tr class="foo"><td>foo</td></tr>"#,
      ELEMENT_WITH_BINDING_COUNT
    )
  ));
  assert!(static_chunks(&code).is_empty(), "{code}");
}

#[test]
fn should_stringify_fully_static_slot_content() {
  let bound = repeat(r#"<div class="foo"></div>"#, ELEMENT_WITH_BINDING_COUNT);

  // the whole slot array is cached, so the chunk is merged into that array
  // instead of splicing the slot's returns
  let code = compile(&format!(r#"<Foo>{bound}</Foo>"#));
  assert_eq!(
    single_chunk(&code),
    (bound.clone(), ELEMENT_WITH_BINDING_COUNT)
  );
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache } from "/vue-jsx-vapor/vdom";
  import { createBlock as _createBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock, withCtx as _withCtx } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createBlock(Foo, null, {
  		default: _withCtx(() => [..._cache[0] || (_cache[0] = [_createStaticVNode("<div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div>", 5)])]),
  		_: 1
  	});
  })();
  "#);

  // named slots go through the same path
  let code = compile(&format!(
    r#"<Foo><template v-slot:foo>{bound}</template></Foo>"#
  ));
  assert_eq!(
    single_chunk(&code),
    (bound.clone(), ELEMENT_WITH_BINDING_COUNT)
  );

  // a single static child owns no array cache, but a one node chunk needs no
  // splice, so it is still stringified
  let plain = repeat(r#"<span class="foo"></span>"#, ELEMENT_WITH_BINDING_COUNT);
  let code = compile(&format!(r#"<Foo><div>{plain}</div></Foo>"#));
  assert_eq!(single_chunk(&code), (format!("<div>{plain}</div>"), 1));

  // each component gets its own cache slot
  let code = compile(&format!(
    r#"<div><Foo>{bound}</Foo><Bar>{bound}</Bar></div>"#
  ));
  assert_eq!(static_chunks(&code).len(), 2, "{code}");
  assert!(
    code.contains("_cache[0]") && code.contains("_cache[1]"),
    "{code}"
  );
}

#[test]
fn should_stringify_partially_static_slot_content() {
  let bound = repeat(r#"<div class="foo"></div>"#, ELEMENT_WITH_BINDING_COUNT);
  let plain = repeat(r#"<span class="foo"></span>"#, ELEMENT_WITH_BINDING_COUNT);

  // the slot's children are generated from the list this transform splices, so
  // a chunk next to a dynamic node is still safe to merge
  let code = compile(&format!(r#"<Foo>{bound}{{ x }}</Foo>"#));
  assert_eq!(
    single_chunk(&code),
    (bound.clone(), ELEMENT_WITH_BINDING_COUNT)
  );
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx-vapor/vdom";
  import { createBlock as _createBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock, withCtx as _withCtx } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createBlock(Foo, null, {
  		default: _withCtx(() => [_cache[0] || (_cache[0] = _createStaticVNode("<div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div>", 5)), _normalizeVNode(() => x)]),
  		_: 1
  	});
  })();
  "#);

  // two chunks around a dynamic node keep consecutive cache slots
  let code = compile(&format!(r#"<Foo>{bound}{{ x }}{plain}</Foo>"#));
  assert_eq!(
    static_chunks(&code),
    vec![
      (bound.clone(), ELEMENT_WITH_BINDING_COUNT),
      (plain.clone(), ELEMENT_WITH_BINDING_COUNT)
    ]
  );
  assert!(
    code.contains("_cache[0]") && code.contains("_cache[1]"),
    "{code}"
  );

  // nested inside the slot, the div's children are spliced in place
  let code = compile(&format!(r#"<Foo><div>{plain}{{ x }}</div></Foo>"#));
  assert_eq!(
    single_chunk(&code),
    (plain.clone(), ELEMENT_WITH_BINDING_COUNT)
  );

  // named slots take the same path
  let code = compile(&format!(
    r#"<Foo>
      {bound}{{ x }}
      <template v-slot:foo>{bound}{{ x }}</template>
    </Foo>"#
  ));
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx-vapor/vdom";
  import { createBlock as _createBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock, withCtx as _withCtx } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createBlock(Foo, null, {
  		foo: _withCtx(() => [_cache[0] || (_cache[0] = _createStaticVNode("<div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div>", 5)), _normalizeVNode(() => x)]),
  		default: _withCtx(() => [_cache[1] || (_cache[1] = _createStaticVNode("<div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div>", 5)), _normalizeVNode(() => x)]),
  		_: 1
  	});
  })();
  "#);
  // the named slot and the implicit default slot each own their returns array,
  // so both are stringified and each gets its own cache slot
  assert_eq!(
    static_chunks(&code),
    vec![
      (bound.clone(), ELEMENT_WITH_BINDING_COUNT),
      (bound.clone(), ELEMENT_WITH_BINDING_COUNT)
    ]
  );
}

#[test]
fn should_stringify_v_slots_default_children() {
  let bound = repeat(r#"<div class="foo"></div>"#, ELEMENT_WITH_BINDING_COUNT);

  // `v-slots` leaves the implicit children in `node.children` instead of moving
  // them into the default slot function, so the root exit pass is the one that
  // sees them. The list it splices is the very list codegen turns into the
  // default slot, so there is nothing to bail for.
  let code = compile(&format!(
    r#"<Foo v-slots={{{{ a: () => b }}}}>{bound}{{ x }}</Foo>"#
  ));
  assert_eq!(
    single_chunk(&code),
    (bound.clone(), ELEMENT_WITH_BINDING_COUNT)
  );
  let default_slot = code.split("default:").nth(1).unwrap();
  assert!(default_slot.contains("_createStaticVNode("), "{code}");
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode, normalizeSlot as _normalizeSlot } from "/vue-jsx-vapor/vdom";
  import { createBlock as _createBlock, createStaticVNode as _createStaticVNode, openBlock as _openBlock } from "vue";
  _openBlock(), _createBlock(Foo, null, {
  	_: 1,
  	default: _normalizeSlot(() => (() => {
  		const _cache = _createVNodeCache("631d214bc2c8427c");
  		return [_cache[0] || (_cache[0] = _createStaticVNode("<div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div><div class=\"foo\"></div>", 5)), _normalizeVNode(() => x)];
  	})()),
  	a: _normalizeSlot(() => b)
  });
  "#);

  // below the threshold nothing is merged, and the static nodes keep their own
  // cache slots
  let two = repeat(r#"<div class="foo"></div>"#, 2);
  let code = compile(&format!(
    r#"<Foo v-slots={{{{ a: () => b }}}}>{two}{{ x }}</Foo>"#
  ));
  assert!(static_chunks(&code).is_empty(), "{code}");
  assert!(code.contains("_cache[1]"), "{code}");
}

#[test]
fn should_stringify_svg() {
  let svg = r#"<svg width="50" height="50" viewBox="0 0 50 50" fill="none" xmlns="http://www.w3.org/2000/svg">"#;
  let repeated = r##"<rect width="50" height="50" fill="#C4C4C4"></rect>"##;
  let code = compile(&format!(
    r#"<div>{svg}{}</svg></div>"#,
    repeat(repeated, ELEMENT_WITH_BINDING_COUNT)
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    format!(
      "{svg}{}</svg>",
      repeat(repeated, ELEMENT_WITH_BINDING_COUNT)
    )
  );
  assert_eq!(count, 1);
}

#[test]
fn should_stringify_mathml() {
  let math = r#"<math xmlns="http://www.w3.org/1998/Math/MathML">"#;
  let repeated = "<ms>1</ms>";
  let code = compile(&format!(
    r#"<div>{math}{}</math></div>"#,
    repeat(repeated, NODE_COUNT)
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    format!("{math}{}</math>", repeat(repeated, NODE_COUNT))
  );
  assert_eq!(count, 1);
}

#[test]
fn should_work_for_option_elements_with_string_values() {
  let code = compile(&format!(
    r#"<div><select>{}</select></div>"#,
    repeat(r#"<option value="1" />"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    format!(
      "<select>{}</select>",
      repeat(r#"<option value="1"></option>"#, ELEMENT_WITH_BINDING_COUNT)
    )
  );
  assert_eq!(count, 1);
}

#[test]
fn should_bail_for_option_elements_with_number_values() {
  let code = compile(&format!(
    r#"<div><select>{}</select></div>"#,
    repeat(r#"<option value={1} />"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  assert!(static_chunks(&code).is_empty(), "{code}");
}

#[test]
fn should_bail_for_option_elements_with_null_values() {
  let code = compile(&format!(
    r#"<div><select><option value={{null}} />{}</select></div>"#,
    repeat(r#"<option value="1" />"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  assert!(static_chunks(&code).is_empty(), "{code}");
}

#[test]
fn eligible_content_plus_non_eligible_content() {
  let code = compile(&format!(
    r#"<div>{}{}<div key="1">1</div>{}</div>"#,
    repeat(r#"<span/>"#, NODE_COUNT),
    "",
    repeat(r#"<span/>"#, NODE_COUNT)
  ));
  // the non-eligible keyed node splits the list into two chunks
  let chunks = static_chunks(&code);
  assert_eq!(chunks.len(), 2, "expected two chunks: {code}");
  for (html, count) in chunks {
    assert_eq!(html, repeat("<span></span>", NODE_COUNT));
    assert_eq!(count, NODE_COUNT);
  }
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache } from "/vue-jsx-vapor/vdom";
  import { createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, createStaticVNode as _createStaticVNode, openBlock as _openBlock } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createElementBlock("div", null, [..._cache[0] || (_cache[0] = [
  		_createStaticVNode("<span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span>", 20),
  		_createElementVNode("div", { key: "1" }, "1", -1),
  		_createStaticVNode("<span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span>", 20)
  	])]);
  })();
  "#);
}

#[test]
fn eligible_content_plus_v_once_node() {
  let code = compile(&format!(
    r#"<div><div v-once>{{ msg }}</div>{}</div>"#,
    repeat(
      r#"<span class="foo">foo</span>"#,
      ELEMENT_WITH_BINDING_COUNT
    )
  ));
  // the v-once node keeps its own cache slot, the rest is still stringified
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    repeat(
      r#"<span class="foo">foo</span>"#,
      ELEMENT_WITH_BINDING_COUNT
    )
  );
  assert_eq!(count, ELEMENT_WITH_BINDING_COUNT);
  assert_snapshot!(code, @r#"
  import { createVNodeCache as _createVNodeCache, normalizeVNode as _normalizeVNode } from "/vue-jsx-vapor/vdom";
  import { createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, createStaticVNode as _createStaticVNode, openBlock as _openBlock, setBlockTracking as _setBlockTracking } from "vue";
  (() => {
  	const _cache = _createVNodeCache("631d214bc2c8427c");
  	return _openBlock(), _createElementBlock("div", null, [_cache[0] || (_setBlockTracking(-1, true), (_cache[0] = _createElementVNode("div", null, [_normalizeVNode(() => msg)])).cacheIndex = 0, _setBlockTracking(1), _cache[0]), _cache[1] || (_cache[1] = _createStaticVNode("<span class=\"foo\">foo</span><span class=\"foo\">foo</span><span class=\"foo\">foo</span><span class=\"foo\">foo</span><span class=\"foo\">foo</span>", 5))]);
  })();
  "#);
}

#[test]
fn should_retain_cached_vnodes_for_custom_elements_with_bound_boolean_attr() {
  for attr in ["disabled", "default", "readonly", "hidden"] {
    let code = compile(&format!(
      r#"<div>{}</div>"#,
      repeat(
        &format!(r#"<my-element {attr}={{false}} />"#),
        ELEMENT_WITH_BINDING_COUNT
      )
    ));
    assert!(static_chunks(&code).is_empty(), "{attr}: {code}");
  }
}

#[test]
fn should_retain_the_cached_subtree_around_a_custom_element_boolean_binding() {
  let code = compile(&format!(
    r#"<div><section>{}<my-element disabled={{0}} /></section></div>"#,
    repeat(r#"<span class="foo" />"#, ELEMENT_WITH_BINDING_COUNT)
  ));
  assert!(static_chunks(&code).is_empty(), "{code}");
}

#[test]
fn should_still_stringify_custom_elements_with_static_attributes() {
  let code = compile(&format!(
    r#"<div>{}</div>"#,
    repeat(
      r#"<my-element disabled title="hello" />"#,
      ELEMENT_WITH_BINDING_COUNT
    )
  ));
  let (html, count) = single_chunk(&code);
  assert_eq!(
    html,
    repeat(
      r#"<my-element disabled title="hello"></my-element>"#,
      ELEMENT_WITH_BINDING_COUNT
    )
  );
  assert_eq!(count, ELEMENT_WITH_BINDING_COUNT);
}

#[test]
fn should_bail_on_namespaced_attributes() {
  // `xlink:href` parses as a `JSXAttributeName::NamespacedName`. Emitting it
  // needs the `ns:name` form, which this pass does not build, so the chunk
  // bails rather than silently dropping the attribute from the HTML.
  let body = r##"<rect width="50" height="50"></rect>"##.repeat(5);
  let with_xlink = compile(&format!(
    r##"<div><svg width="50" height="50"><use xlink:href="#a"></use>{body}</svg></div>"##
  ));
  assert!(static_chunks(&with_xlink).is_empty(), "{with_xlink}");

  // the same tree with a plain `href` stringifies, attribute included
  let with_href = compile(&format!(
    r##"<div><svg width="50" height="50"><use href="#a"></use>{body}</svg></div>"##
  ));
  let (html, _) = single_chunk(&with_href);
  assert!(html.contains(r##"href="#a""##), "{html}");
}
