use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::{
  ArrayExpressionElement, BinaryOperator, ConditionalExpression, Expression, ObjectExpression,
  ObjectPropertyKind, PropertyKey, Statement, Str,
};
use std::borrow::Cow;

use common::text::capitalize;
use common::text::get_text_like_value;
use napi::bindgen_prelude::Either3;

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::event::gen_event_handler;
use crate::generate::expression::gen_expression;
use crate::ir::component::IRProp;
use crate::ir::index::SetDynamicPropsIRNode;
use crate::ir::index::SetPropIRNode;
use common::check::is_constant_node;
use common::check::is_simple_identifier;
use indexmap::IndexMap;
use indexmap::map::Entry;

pub struct HelperConfig<'a> {
  name: &'a str,
  need_key: bool,
  is_svg: bool,
}

fn helpers<'a>(name: &str, is_svg: bool) -> HelperConfig<'a> {
  match name {
    "setElementText" => HelperConfig {
      name: "_setElementText",
      need_key: false,
      is_svg,
    },
    "setHtml" => HelperConfig {
      name: "_setHtml",
      need_key: false,
      is_svg,
    },
    "setClass" => HelperConfig {
      name: "_setClass",
      need_key: false,
      is_svg,
    },
    "setClassName" => HelperConfig {
      name: "setClassName",
      need_key: false,
      is_svg,
    },
    "setStyle" => HelperConfig {
      name: "_setStyle",
      need_key: false,
      is_svg,
    },
    "setValue" => HelperConfig {
      name: "_setValue",
      need_key: false,
      is_svg,
    },
    "setAttr" => HelperConfig {
      name: "_setAttr",
      need_key: true,
      is_svg,
    },
    "setProp" => HelperConfig {
      name: "_setProp",
      need_key: true,
      is_svg,
    },
    "setDOMProp" => HelperConfig {
      name: "_setDOMProp",
      need_key: true,
      is_svg,
    },
    "setDynamicProps" => HelperConfig {
      name: "_setDynamicProps",
      need_key: true,
      is_svg,
    },
    _ => panic!("Unsupported helper name"),
  }
}

pub fn gen_set_prop<'a>(oper: SetPropIRNode<'a>, context: &'a CodegenContext<'a>) -> Statement<'a> {
  let ast = context.ast;
  let SetPropIRNode {
    element,
    prop: IRProp {
      key,
      mut values,
      modifier,
      ..
    },
    tag,
    is_svg,
    ..
  } = oper;

  let mut arguments = ArenaVec::new_in(ast);
  arguments.push(
    Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{}", element), ast), ast).into(),
  );
  let key_value = if let Expression::StringLiteral(key) = &key {
    key.value.as_str().unwrap_or_default()
  } else {
    ""
  };
  let resolved_helper = get_runtime_helper(tag, is_svg, key_value, modifier);
  if key_value == "class"
    && !resolved_helper.is_svg
    && resolved_helper.name == "_setClass"
    && let Some(class_name) = gen_set_class_name(element, &mut values, context)
  {
    return class_name;
  }
  if resolved_helper.need_key {
    arguments.push(gen_expression(key, context, None, false).into());
  }
  arguments.push(gen_prop_value(values, context).into());
  if resolved_helper.is_svg {
    arguments.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  }

  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper(resolved_helper.name), ast),
        ast,
      ),
      None,
      arguments,
      false,
      ast,
    ),
    ast,
  )
}

struct ClassNameEntry<'a> {
  class_name: Cow<'a, str>,
  condition: Option<Expression<'a>>,
  negate: bool,
  value: Option<bool>,
}

// Runtime uses signed bitwise shifts when iterating fragments, so 31 entries
// is the largest safe flag set (1 << 30).
const MAX_CLASS_NAME_ENTRIES: usize = 31;

fn gen_set_class_name<'a>(
  element: i32,
  values: &mut Vec<Expression<'a>>,
  context: &'a CodegenContext<'a>,
) -> Option<Statement<'a>> {
  let ast = context.ast;
  let (prefix, suffix, entries) = resolve_class_name(values, context)?;

  let mut class_fragments: oxc_allocator::Vec<ArrayExpressionElement> = ArenaVec::new_in(ast);
  let entries_len = entries.len();
  for entry in entries.iter() {
    class_fragments.push(
      Expression::new_string_literal(
        SPAN,
        if prefix.is_empty() && entries_len == 1 {
          Str::from_str_in(entry.class_name.as_ref(), ast)
        } else {
          Str::from_str_in(format!(" {}", entry.class_name).as_ref(), ast)
        },
        None,
        ast,
      )
      .into(),
    );
  }

  let fragments = if entries_len == 1 {
    class_fragments.remove(0).into_expression()
  } else {
    Expression::new_array_expression(SPAN, class_fragments, ast)
  };

  let flags = gen_class_flags(entries, context);

  Some(Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setClassName"), ast),
        ast,
      ),
      None,
      ArenaVec::from_iter_in(
        [
          Some(
            Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{}", element), ast), ast)
              .into(),
          ),
          Some(flags.into()),
          Some(fragments.into()),
          if !prefix.is_empty() {
            Some(
              Expression::new_string_literal(SPAN, Str::from_str_in(&prefix, ast), None, ast)
                .into(),
            )
          } else if !suffix.is_empty() {
            Some(Expression::new_string_literal(SPAN, "", None, ast).into())
          } else {
            None
          },
          if !suffix.is_empty() {
            Some(
              Expression::new_string_literal(SPAN, Str::from_str_in(&suffix, ast), None, ast)
                .into(),
            )
          } else {
            None
          },
        ]
        .into_iter()
        .flatten(),
        ast,
      ),
      false,
      ast,
    ),
    ast,
  ))
}

fn resolve_class_name<'a>(
  values: &mut Vec<Expression<'a>>,
  context: &'a CodegenContext<'a>,
) -> Option<(Cow<'a, str>, Cow<'a, str>, Vec<ClassNameEntry<'a>>)> {
  let mut prefix = Cow::Borrowed("");
  let mut suffix = Cow::Borrowed("");
  let mut entries: Vec<ClassNameEntry> = vec![];
  let mut saw_dynamic = false;
  let mut saw_suffix = false;

  for value in values.iter_mut() {
    if let Some(static_value) = get_text_like_value(value) {
      let normalized = normalize_class(static_value);
      if !normalized.is_empty() {
        if saw_suffix {
          suffix = append_class(suffix, normalized);
        } else if saw_dynamic {
          saw_suffix = true;
          suffix = append_class(suffix, normalized);
        } else {
          prefix = append_class(prefix, normalized)
        }
      }
      continue;
    };

    if saw_suffix {
      return None;
    }
    saw_dynamic = true;

    if let Expression::ObjectExpression(value) = value {
      if !resolve_object_class_name(value, &mut entries, context) {
        return None;
      }
    } else if let Expression::ConditionalExpression(value) = value {
      if !resolve_condition_class_name(value, &mut entries, context) {
        return None;
      }
    } else {
      return None;
    }
  }

  if entries.len() <= MAX_CLASS_NAME_ENTRIES {
    Some((prefix, suffix, entries))
  } else {
    None
  }
}

fn resolve_object_class_name<'a>(
  value: &mut ObjectExpression<'a>,
  entries: &mut Vec<ClassNameEntry<'a>>,
  context: &'a CodegenContext<'a>,
) -> bool {
  for prop in value.properties.iter_mut() {
    if let ObjectPropertyKind::ObjectProperty(prop) = prop {
      if prop.key.is_computed() {
        return false;
      }

      let Some(raw_class_name) = (match &prop.key {
        PropertyKey::StaticIdentifier(key) => Some(key.name.as_str()),
        PropertyKey::StaticStringLiteral(key) => Some(key.value.as_str().unwrap_or_default()),
        _ => None,
      }) else {
        return false;
      };

      let class_name = normalize_class(Cow::Borrowed(raw_class_name));
      // Empty normalized keys contribute no class and no flag bit.
      if class_name.is_empty() {
        continue;
      }

      let mut value = None;
      let condition = if let Expression::BooleanLiteral(prop_value) = &prop.value {
        value = Some(prop_value.value);
        None
      } else {
        Some(prop.value.clone_in(context.ast.allocator()))
      };
      entries.push(ClassNameEntry {
        class_name,
        condition,
        negate: false,
        value,
      })
    } else {
      return false;
    }
  }
  true
}

fn resolve_condition_class_name<'a>(
  value: &mut ConditionalExpression<'a>,
  entries: &mut Vec<ClassNameEntry<'a>>,
  context: &'a CodegenContext<'a>,
) -> bool {
  let consequent = get_text_like_value(&value.consequent).map(normalize_class);
  let alternate = get_text_like_value(&value.alternate).map(normalize_class);
  let consequent_is_empty = consequent
    .as_ref()
    .is_some_and(|consequent| consequent.is_empty());
  let alternate_is_empty = alternate
    .as_ref()
    .is_some_and(|alternate| alternate.is_empty());

  if let Some(consequent) = consequent
    && alternate_is_empty
  {
    entries.push(ClassNameEntry {
      class_name: consequent,
      condition: Some(value.test.take_in(&context.ast.allocator())),
      negate: false,
      value: None,
    });
    true
  } else if let Some(alternate) = alternate
    && consequent_is_empty
  {
    entries.push(ClassNameEntry {
      class_name: alternate,
      condition: Some(value.test.take_in(&context.ast.allocator())),
      negate: true,
      value: None,
    });
    true
  } else {
    false
  }
}

fn normalize_class<'a>(base: Cow<'a, str>) -> Cow<'a, str> {
  let normalized = base.split_whitespace().collect::<Vec<_>>().join(" ");

  match base {
    Cow::Borrowed(s) if normalized == s => Cow::Borrowed(s),
    Cow::Owned(s) if normalized == s => Cow::Owned(s),
    _ => Cow::Owned(normalized),
  }
}

fn gen_class_flags<'a>(
  entries: Vec<ClassNameEntry<'a>>,
  context: &'a CodegenContext<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  let mut values = ArenaVec::new_in(ast);

  for (index, entry) in entries.into_iter().enumerate() {
    let bit = 1 << index;
    if let Some(value) = entry.value {
      values.push(if value {
        Expression::new_numeric_literal(SPAN, bit as f64, None, ast)
      } else {
        Expression::new_number_0(SPAN, ast)
      });
      continue;
    }

    values.push(Expression::new_parenthesized_expression(
      SPAN,
      Expression::new_conditional_expression(
        SPAN,
        gen_expression(entry.condition.unwrap(), context, None, false),
        if entry.negate {
          Expression::new_number_0(SPAN, ast)
        } else {
          Expression::new_numeric_literal(SPAN, bit as f64, None, ast)
        },
        if entry.negate {
          Expression::new_numeric_literal(SPAN, bit as f64, None, ast)
        } else {
          Expression::new_number_0(SPAN, ast)
        },
        ast,
      ),
      ast,
    ));
  }

  let values_len = values.len();
  if values.len() > 1 {
    let mut result = values.remove(0);
    for value in values {
      result =
        Expression::new_binary_expression(SPAN, result, BinaryOperator::BitwiseOR, value, ast);
    }
    result
  } else if values_len == 1 {
    values.remove(0)
  } else {
    Expression::new_number_0(SPAN, ast)
  }
}

fn append_class<'a>(base: Cow<'a, str>, value: Cow<'a, str>) -> Cow<'a, str> {
  if !base.is_empty() {
    if !value.is_empty() {
      Cow::Owned(format!("{} {}", base, value))
    } else {
      base
    }
  } else {
    value
  }
}

fn get_runtime_helper<'a>(
  tag: &str,
  is_svg: bool,
  key: &str,
  modifier: Option<&str>,
) -> HelperConfig<'a> {
  let tag_name = tag.to_uppercase();
  if let Some(modifier) = modifier {
    return if modifier.eq(".") {
      if let Some(result) = get_special_helper(key, &tag_name, is_svg) {
        result
      } else {
        helpers("setDOMProp", false)
      }
    } else if is_svg {
      helpers("setAttr", true)
    } else {
      helpers("setAttr", false)
    };
  }

  // 1. special handling for value / style / class / textContent /  innerHTML
  if let Some(helper) = get_special_helper(key, &tag_name, is_svg) {
    return helper;
  };

  // 2. Aria DOM properties shared between all Elements in
  //    https://developer.mozilla.org/en-US/docs/Web/API/Element
  if key.starts_with("aria")
    && key
      .chars()
      .nth(4)
      .map(|c| c.is_ascii_uppercase())
      .unwrap_or(false)
  {
    return helpers("setDOMProp", false);
  }

  // 3. SVG: always attribute
  if is_svg {
    return helpers("setAttr", true);
  }

  // 4. respect shouldSetAsAttr used in vdom and setDynamicProp for consistency
  //    also fast path for presence of hyphen (covers data-* and aria-*)
  if should_set_as_attr(&tag_name, key) || key.contains("-") {
    return helpers("setAttr", false);
  }

  // 5. Fallback to setDOMProp, which has a runtime `key in el` check to
  // ensure behavior consistency with vdom
  helpers("setProp", false)
}

// The following attributes must be set as attribute
fn should_set_as_attr(tag_name: &str, key: &str) -> bool {
  // these are enumerated attrs, however their corresponding DOM properties
  // are actually booleans - this leads to setting it with a string "false"
  // value leading it to be coerced to `true`, so we need to always treat
  // them as attributes.
  // Note that `contentEditable` doesn't have this problem: its DOM
  // property is also enumerated string values.
  if key == "spellcheck" || key == "draggable" || key == "translate" || key == "autocorrect" {
    return true;
  }

  // #1787, #2840 form property on form elements is readonly and must be set as attribute.
  if key == "form" {
    return true;
  }

  // #1526 <input list> must be set as attribute
  if key == "list" && tag_name == "INPUT" {
    return true;
  }

  // #8780 the width or height of embedded tags must be set as attribute
  if (key == "width" || key == "height")
    && (tag_name == "IMG" || tag_name == "VIDEO" || tag_name == "CANVAS" || tag_name == "SOURCE")
  {
    return true;
  }

  false
}

fn can_set_value_directly(tag_name: &str) -> bool {
  tag_name != "PROGRESS" &&
    // custom elements may use _value internally
    !tag_name.contains("-")
}

fn get_special_helper<'a>(
  key_name: &str,
  tag_name: &str,
  is_svg: bool,
) -> Option<HelperConfig<'a>> {
  // special case for 'value' property
  match key_name {
    "value" if can_set_value_directly(tag_name) => Some(helpers("setValue", false)),
    // for svg, class should be set as attribute
    "class" => Some(helpers("setClass", is_svg)),
    "style" => Some(helpers("setStyle", false)),
    "innerHTML" => Some(helpers("setHtml", false)),
    "textContent" => Some(helpers("setElementText", false)),
    _ => None,
  }
}

// the key a static prop ends up under, which is also the key it is merged under
fn get_static_prop_key_name(
  key: &str,
  modifier: Option<&str>,
  handler: bool,
  handler_modifier_postfix: &str,
  // like vdom, an element keeps the case of its event name
  preserve_case: bool,
) -> String {
  if handler {
    if preserve_case && key.chars().any(|c| c.is_ascii_uppercase()) {
      format!("on:{}{}", key, handler_modifier_postfix)
    } else {
      format!(
        "on{}{}{}",
        key[0..1].to_uppercase(),
        &key[1..],
        handler_modifier_postfix
      )
    }
  } else {
    format!(
      "{}{}{}",
      modifier.unwrap_or(""),
      key,
      handler_modifier_postfix
    )
  }
}

pub(crate) fn get_handler_modifier_postfix<'a>(options: &[Cow<'a, str>]) -> String {
  if options.is_empty() {
    return String::new();
  }
  options
    .iter()
    .map(|option| capitalize(option.clone()))
    .collect::<Vec<_>>()
    .join("")
}

// dynamic key props and {...obj} will reach here
pub fn gen_dynamic_props<'a>(
  oper: SetDynamicPropsIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;
  let dynamic_prop_names = get_dynamic_prop_names(&oper);
  let is_svg = oper.is_svg;
  let values = oper.props.into_iter().map(|props| {
    match props {
      Either3::A(props) => gen_literal_object_props(props, context, false).into(),
      Either3::B(prop) => gen_literal_object_props(vec![prop], context, false).into(),
      // {...obj} / v-on={obj}
      Either3::C(props) => {
        let value = gen_expression(props.value, context, None, false);
        if props.handler {
          // a `v-on` object merged into the other props: the runtime reads the
          // `on*` keys of the merged object, so the raw keys are mapped first
          // like vdom's toHandlers
          Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(context.options.helper("_toHandlers"), ast),
              ast,
            ),
            None,
            ArenaVec::from_array_in(
              [
                value.into(),
                Expression::new_boolean_literal(SPAN, true, ast).into(),
              ],
              ast,
            ),
            false,
            ast,
          )
          .into()
        } else {
          value.into()
        }
      }
    }
  });

  let mut arguments = ArenaVec::new_in(ast);
  arguments.push(
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(&format!("_n{}", oper.element), ast),
      ast,
    )
    .into(),
  );
  arguments
    .push(Expression::new_array_expression(SPAN, ArenaVec::from_iter_in(values, ast), ast).into());
  // keep the flag in its own position
  if let Some(names) = &dynamic_prop_names {
    arguments.push(
      Expression::new_array_expression(
        SPAN,
        ArenaVec::from_iter_in(
          names.iter().map(|name| {
            Expression::new_string_literal(SPAN, Str::from_str_in(name, ast), None, ast).into()
          }),
          ast,
        ),
        ast,
      )
      .into(),
    );
  } else if is_svg {
    arguments.push(Expression::new_null_literal(SPAN, ast).into());
  }
  if is_svg {
    arguments.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  }
  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setDynamicProps"), ast),
        ast,
      ),
      None,
      arguments,
      false,
      ast,
    ),
    ast,
  )
}

// vdom writes every static key with a dynamic value during hydration
// (`dynamicProps`); once such a key is merged with a spread the runtime can no
// longer tell it apart, so the list has to be passed along. upstream hoists it
// next to the templates - the runtime only reads it and the call rebuilds its
// arguments on every effect run anyway, so it is inlined here.
fn get_dynamic_prop_names<'a>(oper: &SetDynamicPropsIRNode<'a>) -> Option<Vec<String>> {
  let mut names: Vec<String> = vec![];
  for props in &oper.props {
    let Either3::A(props) = props else {
      continue;
    };
    for prop in props {
      let Expression::StringLiteral(key) = &prop.key else {
        continue;
      };
      // only to keep the list short: the runtime ignores the flag for class /
      // style / handlers and `.prop` forces itself
      if prop.modifier == Some(".")
        || prop.handler
        || key.value == "class"
        || key.value == "style"
        || !prop.values.iter().any(|value| !is_constant_node(value))
      {
        continue;
      }
      names.push(get_static_prop_key_name(
        key.value.as_str().unwrap_or_default(),
        prop.modifier,
        prop.handler,
        &get_handler_modifier_postfix(
          &prop
            .handler_modifiers
            .as_ref()
            .map(|modifiers| modifiers.options.clone())
            .unwrap_or_default(),
        ),
        false,
      ));
    }
  }
  if names.is_empty() {
    return None;
  }
  Some(names)
}

pub fn gen_literal_object_props<'a>(
  props: Vec<IRProp<'a>>,
  context: &'a CodegenContext<'a>,
  is_component: bool,
) -> Expression<'a> {
  let ast = context.ast;
  let mut entries: Vec<Option<ObjectPropertyKind<'a>>> = vec![];
  // props sharing a listener key, e.g. `onClick_stop` and `onClick`, take one
  // entry listing every handler like mergeProps: the first occurrence reserves
  // the entry, the loop after fills it
  let mut groups: IndexMap<String, (PropertyKey<'a>, Vec<Expression<'a>>, usize)> = IndexMap::new();

  for prop in props {
    let IRProp {
      key,
      values,
      modifier,
      handler,
      handler_modifiers,
      runtime_camelize,
      ..
    } = prop;
    let options = handler_modifiers
      .as_ref()
      .map(|modifiers| modifiers.options.clone())
      .unwrap_or_default();

    let value = if handler {
      let (keys, non_keys) = handler_modifiers
        .map(|modifiers| (modifiers.keys, modifiers.non_keys))
        .unwrap_or_default();
      gen_event_handler(context, values, &keys, &non_keys, false)
    } else {
      gen_prop_value(values, context)
    };

    if handler && let Expression::StringLiteral(key) = key {
      let key_name = get_static_prop_key_name(
        key.value.as_str().unwrap_or_default(),
        modifier,
        handler,
        &get_handler_modifier_postfix(&options),
        !is_component,
      );
      match groups.entry(key_name) {
        Entry::Occupied(mut entry) => entry.get_mut().1.push(value),
        Entry::Vacant(entry) => {
          let index = entries.len();
          entries.push(None);
          entry.insert((
            gen_prop_key(
              Expression::StringLiteral(key),
              runtime_camelize,
              modifier,
              handler,
              options,
              !is_component,
              context,
            ),
            vec![value],
            index,
          ));
        }
      }
      continue;
    }

    entries.push(Some(ObjectPropertyKind::new_object_property(
      SPAN,
      gen_prop_key(
        key,
        runtime_camelize,
        modifier,
        handler,
        options,
        false,
        context,
      ),
      value,
      false,
      ast,
    )));
  }

  for (_, (key_frag, mut handlers, index)) in groups {
    let value = if handlers.len() > 1 {
      Expression::new_array_expression(
        SPAN,
        ArenaVec::from_iter_in(handlers.into_iter().map(|handler| handler.into()), ast),
        ast,
      )
    } else {
      handlers.remove(0)
    };
    entries[index] = Some(ObjectPropertyKind::new_object_property(
      SPAN, key_frag, value, false, ast,
    ));
  }

  Expression::new_object_expression(
    SPAN,
    ArenaVec::from_iter_in(entries.into_iter().flatten(), ast),
    ast,
  )
}

pub fn gen_prop_key<'a>(
  node: Expression<'a>,
  runtime_camelize: bool,
  modifier: Option<&str>,
  handler: bool,
  options: Vec<Cow<'a, str>>,
  preserve_case: bool,
  context: &'a CodegenContext<'a>,
) -> PropertyKey<'a> {
  let ast = context.ast;

  let handler_modifier_postfix = get_handler_modifier_postfix(&options);
  // static arg was transformed by v-bind transformer
  if let Expression::StringLiteral(node) = node {
    // only quote keys if necessary
    let key_name = get_static_prop_key_name(
      node.value.as_str().unwrap_or_default(),
      modifier,
      handler,
      &handler_modifier_postfix,
      preserve_case,
    );
    let key_name = if is_simple_identifier(&key_name) {
      &key_name
    } else {
      &format!("\"{}\"", key_name)
    };
    return PropertyKey::new_static_identifier(node.span, Str::from_str_in(key_name, ast), ast);
  }

  let mut key = gen_expression(node, context, None, false);
  if runtime_camelize {
    key = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_camelize"), ast),
        ast,
      ),
      None,
      ArenaVec::from_value_in(key.into(), ast),
      false,
      ast,
    )
  }
  if handler {
    key = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_toHandlerKey"), ast),
        ast,
      ),
      None,
      ArenaVec::from_value_in(key.into(), ast),
      false,
      ast,
    )
  }

  if let Some(modifier) = modifier {
    let left = Expression::new_binary_expression(
      SPAN,
      Expression::new_string_literal(
        SPAN,
        Str::from_str_in(&format!("\"{}\" + ", modifier), ast),
        None,
        ast,
      ),
      BinaryOperator::Addition,
      key,
      ast,
    );
    if !handler_modifier_postfix.is_empty() {
      Expression::new_binary_expression(
        SPAN,
        left,
        BinaryOperator::Addition,
        Expression::new_string_literal(
          SPAN,
          Str::from_str_in(&format!("\"{}\" + ", handler_modifier_postfix), ast),
          None,
          ast,
        ),
        ast,
      )
      .into()
    } else {
      left.into()
    }
  } else {
    key.into()
  }
}

pub fn gen_prop_value<'a>(
  mut values: Vec<Expression<'a>>,
  context: &'a CodegenContext<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  if values.len() == 1 {
    return gen_expression(values.remove(0), context, None, false);
  }
  Expression::new_array_expression(
    SPAN,
    ArenaVec::from_iter_in(
      values
        .into_iter()
        .map(|value| gen_expression(value, context, None, false).into()),
      ast,
    ),
    ast,
  )
}
