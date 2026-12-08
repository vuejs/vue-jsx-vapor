use oxc_ast::ast::{
  ArrayExpressionElement, Expression, JSXAttribute, JSXAttributeItem, JSXAttributeName,
  JSXAttributeValue, JSXElement, Str,
};
use std::borrow::Cow;

use smallvec::SmallVec;

use oxc_allocator::{GetAllocator, TakeIn};
use oxc_ast::builder::AstBuilder;
use oxc_span::{SPAN, SourceType, Span};

use crate::{
  check::{
    is_custom_element, is_event, is_event_option_modifier, is_jsx_component, is_keyboard_event,
    is_non_key_modifier, is_simple_identifier, maybe_key_modifier,
  },
  expression::{jsx_attribute_value_to_expression, parse_expression},
  options::TransformOptions,
  text::get_tag_name,
};

#[derive(Debug)]
pub struct DirectiveNode<'a> {
  pub exp: Option<Expression<'a>>,
  pub arg: Option<Expression<'a>>,
  /// Whether [`Self::arg`] names a property statically (`v-model:foo`,
  /// `v-slot:bar`) instead of being evaluated (`v-model:[foo]`).
  ///
  /// `PropertyKey` encodes this in the variant, but `arg` is kept as an
  /// `Expression` for the transforms that only want the value, so the flag has to
  /// travel alongside it. It cannot be recovered from the expression afterwards:
  /// `v-model:"a-b"` and `v-model:["a-b"]` produce the very same node.
  pub is_static: bool,
  pub modifiers: Vec<String>,
  pub span: Span,
}

pub fn resolve_prop_name(name_string: &str) -> SmallVec<[&str; 1]> {
  let mut name_splited: SmallVec<[&str; 1]> = name_string.split("_").collect();
  if name_string.starts_with("_")
    && let Some(offset) = name_string.chars().position(|s| s != '_')
  {
    name_splited = name_splited.drain(offset..).collect();
    name_splited[0] = &name_string[0..offset + name_splited[0].len()];
  }
  name_splited
}

pub fn resolve_directive<'a>(
  node: &'a mut JSXAttribute<'a>,
  ast: &AstBuilder<'a>,
) -> DirectiveNode<'a> {
  let mut arg_string = Cow::default();
  let mut is_namespace = false;
  let (arg_span, name_string) = match &node.name {
    JSXAttributeName::Identifier(name) => (name.span, name.name.as_str()),
    JSXAttributeName::NamespacedName(name) => {
      is_namespace = true;
      arg_string = Cow::Borrowed(name.name.name.as_str());
      (
        Span::new(name.name.span.start + 1, name.name.span.end - 1),
        name.namespace.name.as_str(),
      )
    }
  };
  let mut arg = None;
  let mut modifiers = vec![];
  let mut is_static = true;
  let exp = if let Some(value) = node.value.as_mut() {
    if let JSXAttributeValue::ExpressionContainer(value) = value
      && let Some(Expression::ArrayExpression(arr)) = value.expression.as_expression_mut()
      && !arr.elements.is_empty()
      && let Some(value) = arr.elements.remove(0).as_expression_mut()
    {
      if !arr.elements.is_empty()
        && arr
          .elements
          .first()
          .is_some_and(|element| !matches!(element, ArrayExpressionElement::ArrayExpression(_)))
        && let Some(element) = arr.elements.remove(0).as_expression_mut()
        && !is_namespace
      {
        is_static = element.is_literal();
        arg = Some(element.take_in(&ast.allocator()));
      }
      if !arr.elements.is_empty()
        && let Some(Expression::ArrayExpression(element)) =
          arr.elements.remove(0).as_expression_mut()
      {
        for modify in element.elements.iter() {
          if let Some(Expression::StringLiteral(modify)) = modify.as_expression() {
            modifiers.push(modify.value.as_str().unwrap_or_default().to_string());
          }
        }
      }
      Some(value.take_in(&ast.allocator()))
    } else {
      jsx_attribute_value_to_expression(value, ast)
    }
  } else {
    None
  };

  if !matches!(node.name, JSXAttributeName::NamespacedName(_)) {
    if modifiers.is_empty() {
      let name_string_splited = resolve_prop_name(name_string);
      if name_string_splited.len() > 1 {
        modifiers = name_string_splited[1..]
          .iter()
          .map(|s| s.to_string())
          .collect();
      }
    }
  } else {
    let splited = arg_string.split("$").collect::<Vec<_>>();
    if splited.len() > 2 {
      is_static = false;
      if modifiers.is_empty() && !splited[2].is_empty() {
        modifiers = splited[2][1..]
          .split("_")
          .map(|s| s.to_string())
          .collect::<Vec<_>>();
      }
      // Bind first so the `SmallVec` temporary (and its borrow of
      // `arg_string`) is dropped before the assignment below.
      let joined = resolve_prop_name(splited[1]).join(".");
      arg_string = Cow::Owned(joined);
    } else {
      let mut splited = resolve_prop_name(arg_string.as_ref())
        .into_iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
      arg_string = Cow::Owned(splited.remove(0));
      if modifiers.is_empty() {
        modifiers = splited;
      }
    }
  }

  if !arg_string.is_empty()
    && let JSXAttributeName::NamespacedName(_) = &node.name
  {
    arg = if is_static {
      Some(Expression::new_string_literal(
        SPAN,
        Str::from_str_in(&arg_string, ast),
        None,
        ast,
      ))
    } else {
      parse_expression(&arg_string, arg_span, ast.allocator(), SourceType::jsx())
    }
  };

  DirectiveNode {
    arg,
    is_static,
    exp,
    modifiers,
    span: node.span,
  }
}

macro_rules! define_find_prop {
  ($fn_name:ident, $node_type: ty, $ret_type: ty, $iter: tt) => {
    pub fn $fn_name<'a>(node: $node_type, key: Vec<&str>) -> Option<$ret_type> {
      for attr in node.opening_element.attributes.$iter() {
        if let JSXAttributeItem::Attribute(attr) = attr {
          let name = match &attr.name {
            JSXAttributeName::Identifier(name) => name.name.as_str(),
            JSXAttributeName::NamespacedName(name) => name.namespace.name.as_str(),
          };
          let name = name.split('_').next().unwrap_or_default();
          if !name.is_empty() && key.contains(&name) {
            return Some(attr);
          }
        }
      }
      None
    }
  };
}
define_find_prop!(find_prop, &'a JSXElement<'a>, &'a JSXAttribute<'a>, iter);
define_find_prop!(
  find_prop_mut,
  &'a mut JSXElement<'a>,
  &'a mut JSXAttribute<'a>,
  iter_mut
);

pub fn get_modifier_prop_name(name: &str) -> String {
  let is_simple = is_simple_identifier(name);
  format!(
    "{}{}Modifiers{}{}",
    if is_simple { "" } else { "\"" },
    if name == "modelValue" || name == "model-value" {
      "model"
    } else {
      name
    },
    if name == "model" { "$" } else { "" },
    if is_simple { "" } else { "\"" },
  )
}

#[derive(Clone, Debug)]
pub struct Modifiers<'a> {
  // modifiers for addEventListener() options, e.g. .passive & .capture
  pub options: Vec<Cow<'a, str>>,
  // modifiers that needs runtime guards, withKeys
  pub keys: Vec<Cow<'a, str>>,
  // modifiers that needs runtime guards, withModifiers
  pub non_keys: Vec<Cow<'a, str>>,
}

pub fn resolve_modifiers<'a>(key_string: &str, modifiers: Vec<&'a str>) -> Modifiers<'a> {
  let mut key_modifiers = vec![];
  let mut non_key_modifiers = vec![];
  let mut event_option_modifiers = vec![];

  for modifier in modifiers {
    let modifier = Cow::Borrowed(modifier);
    if is_event_option_modifier(&modifier) {
      // eventOptionModifiers: modifiers for addEventListener() options,
      // e.g. .passive & .capture
      event_option_modifiers.push(modifier);
    } else {
      // runtimeModifiers: modifiers that needs runtime guards
      if maybe_key_modifier(&modifier) {
        if !key_string.is_empty() {
          if is_keyboard_event(key_string) {
            key_modifiers.push(modifier);
          } else {
            non_key_modifiers.push(modifier)
          }
        } else {
          key_modifiers.push(modifier.clone());
          non_key_modifiers.push(modifier)
        }
      } else if is_non_key_modifier(&modifier) {
        non_key_modifiers.push(modifier)
      } else {
        key_modifiers.push(modifier)
      }
    }
  }

  Modifiers {
    keys: key_modifiers,
    non_keys: non_key_modifiers,
    options: event_option_modifiers,
  }
}

#[derive(Default, Debug)]
pub struct Directives<'a> {
  pub tag_name: &'a str,
  pub is_component: bool,
  pub is_custom_element: bool,
  /// created imperatively by `_createPlainElement` instead of from its parent's
  /// template string: a custom element, or an html element the parser would
  /// move out of foreign content
  pub use_create_element: bool,
  pub is_template: bool,
  /// a `v-bind` with a dynamic key or a spread may carry a `type`
  pub has_dynamic_key_v_bind: bool,
  /// listener keys may collide with a spread or a `v-on` object, so listeners
  /// are emitted as props for the codegen to merge them (vapor only)
  pub merges_listeners: bool,
  pub v_if: Option<&'a mut JSXAttribute<'a>>,
  pub v_else_if: Option<&'a mut JSXAttribute<'a>>,
  pub v_else: Option<&'a mut JSXAttribute<'a>>,
  pub v_for: Option<&'a mut JSXAttribute<'a>>,
  pub v_once: Option<&'a mut JSXAttribute<'a>>,
  pub v_memo: Option<&'a mut JSXAttribute<'a>>,
  pub v_show: Option<&'a mut JSXAttribute<'a>>,
  pub v_slots: Option<&'a mut JSXAttribute<'a>>,
  pub v_slot: Option<&'a mut JSXAttribute<'a>>,
  pub key: Option<&'a mut JSXAttribute<'a>>,
  pub _ref: Option<&'a mut JSXAttribute<'a>>,
  pub _type: Option<&'a mut JSXAttribute<'a>>,
  pub value: Option<&'a mut JSXAttribute<'a>>,
}

impl<'a> Directives<'a> {
  pub fn new(node: &'a mut JSXElement<'a>, options: &TransformOptions<'a>) -> Directives<'a> {
    let mut directives = Directives {
      tag_name: get_tag_name(node, options),
      is_component: is_jsx_component(node),
      is_custom_element: is_custom_element(node),
      has_dynamic_key_v_bind: false,
      ..Default::default()
    };
    let mut has_v_on_object = false;
    let mut has_static_listener = false;
    for dir in node.opening_element.attributes.iter_mut() {
      if let JSXAttributeItem::Attribute(dir) = dir {
        if !has_static_listener && let JSXAttributeName::Identifier(name) = &dir.name {
          let name = name.name.as_str();
          if name == "v-on" {
            if dir.value.is_some() {
              has_v_on_object = true;
            }
          } else if is_event(name)
            // a delegated listener never joins the props merge, so it cannot
            // collide; `is_event` rules out a leading underscore`
            && !name.split('_').skip(1).any(|modifier| modifier == "delegate")
          {
            has_static_listener = true;
          }
        }
        let dir_name = match &dir.name {
          JSXAttributeName::Identifier(name) => name.name,
          JSXAttributeName::NamespacedName(name) => name.namespace.name,
        };
        match dir_name.as_str() {
          "v-if" => directives.v_if = Some(dir),
          "v-else-if" => directives.v_else_if = Some(dir),
          "v-else" => directives.v_else = Some(dir),
          "v-for" => directives.v_for = Some(dir),
          "v-once" => directives.v_once = Some(dir),
          "v-memo" => directives.v_memo = Some(dir),
          "v-show" => directives.v_show = Some(dir),
          "v-slot" => directives.v_slot = Some(dir),
          "v-slots" => directives.v_slots = Some(dir),
          "key" => directives.key = Some(dir),
          "ref" => directives._ref = Some(dir),
          "type" => directives._type = Some(dir),
          "value" => directives.value = Some(dir),
          _ => (),
        }
      } else {
        directives.has_dynamic_key_v_bind = true;
      }
    }
    directives.merges_listeners =
      directives.has_dynamic_key_v_bind || (has_v_on_object && has_static_listener);
    if directives.tag_name == "template"
      && (directives.v_if.is_some()
        || directives.v_else_if.is_some()
        || directives.v_else.is_some()
        || directives.v_for.is_some()
        || directives.v_slot.is_some())
    {
      directives.is_template = true;
    }
    directives
  }
}
