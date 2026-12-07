use common::{
  check::{is_boolean_attr, is_reserved_prop, is_special_boolean_attr},
  directive::{Directives, resolve_prop_name},
  expression::jsx_attribute_value_to_expression,
  text::{camelize, decode_attr_value, get_text_like_value},
};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::{
  Argument, ArrayExpression, ArrayExpressionElement, Expression, JSXAttribute, JSXAttributeName,
  JSXAttributeValue, Str, StringLiteral,
};
use oxc_str::JSStr;
use std::borrow::Cow;

use oxc_span::SPAN;

use crate::transform::{
  DirectiveTransformResult, TransformContext, transform_element::is_runtime_only_prop,
};

// Components receive a static style as an object, like the vdom compiler's
// transformStyle. `normalizeStyle` parses the strings of a style array, so the
// raw CSS is handed to the runtime instead of being parsed by the compiler:
// `style="color: red"` -> `_normalizeStyle(["color: red"])`.
fn gen_normalize_style<'a>(css: &str, context: &'a TransformContext<'a>) -> Expression<'a> {
  let ast = context.ast;
  Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_normalizeStyle"), ast),
      ast,
    ),
    None,
    ArenaVec::from_array_in(
      [Argument::ArrayExpression(ArrayExpression::boxed(
        SPAN,
        ArenaVec::from_array_in(
          [ArrayExpressionElement::StringLiteral(StringLiteral::boxed(
            SPAN,
            Str::from_str_in(css, ast),
            None,
            ast,
          ))],
          ast,
        ),
        ast,
      ))],
      ast,
    ),
    false,
    ast,
  )
}

// `true-value` / `false-value` are only read back by `v-model` on a checkbox,
// and a dynamic `type` can still make the element a checkbox at runtime.
fn is_checkbox_value_prop(directives: &Directives, key: &str) -> bool {
  if directives.tag_name != "input" || !matches!(key, "true-value" | "false-value") {
    return false;
  }
  match &directives._type {
    Some(attr) => match &attr.value {
      Some(JSXAttributeValue::ExpressionContainer(_)) => true,
      Some(JSXAttributeValue::StringLiteral(value)) => value.value == "checkbox",
      _ => false,
    },
    None => directives.has_dynamic_key_v_bind,
  }
}

// Props `v-model` reads back off the element as raw values (`_value`,
// `_trueValue`, `_falseValue`), so a bound number literal has to keep its type.
fn is_model_value_prop(directives: &Directives, key: &str) -> bool {
  (key == "value"
    && matches!(
      directives.tag_name,
      "input" | "option" | "textarea" | "select"
    ))
    || is_checkbox_value_prop(directives, key)
}

pub fn transform_v_bind<'a>(
  directives: &Directives,
  dir: &'a mut JSXAttribute<'a>,
  context: &'a TransformContext<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  let ast = context.ast;
  let name_string = match &dir.name {
    JSXAttributeName::Identifier(name) => name.name.as_str(),
    JSXAttributeName::NamespacedName(name) => name.span.source_text(context.source_text),
  };
  let name_splited: Vec<&str> = resolve_prop_name(name_string);
  // same as vdom: the key of a `<slot>` is also a slot prop
  let slot_key = name_splited[0] == "key" && directives.tag_name == "slot";
  if is_reserved_prop(name_splited[0]) && !slot_key {
    return None;
  }
  let modifiers = name_splited[1..].to_vec();
  let modifier = if modifiers.contains(&"prop") {
    Some(".")
  } else if modifiers.contains(&"attr") {
    Some("^")
  } else {
    None
  };

  let mut arg = StringLiteral::boxed(SPAN, JSStr::from_str_in(name_splited[0], ast), None, ast);
  if modifiers.contains(&"camel") {
    let camelized = camelize(Cow::Borrowed(arg.value.as_str().unwrap_or_default()));
    arg.value = JSStr::from_str_in(&camelized, ast)
  }
  let arg_name = arg.value.as_str().unwrap_or_default();

  let value = if let Some(value) = dir.value.as_mut() {
    if let Some(value) = match value {
      JSXAttributeValue::ExpressionContainer(value) => {
        let expression = value.expression.as_expression_mut()?;
        // A number literal loses its type as soon as it is stringified into
        // the template, so hold it back wherever the value is consumed as a
        // raw value: component, slot outlet and custom element props, a
        // `.prop` binding sets a dom property from the raw value, boolean
        // attributes are folded from the type of the value itself, v-model
        // reads its value props back off the element, and runtime-only props
        // never reach the template. With `.attr`, `setAttr` still checks
        // special boolean attributes and stores raw checkbox true/false values
        // before calling `setAttribute`.
        let exclude_number = (directives.is_component || directives.tag_name == "slot")
          || modifiers.contains(&"prop")
          || is_special_boolean_attr(arg_name)
          || is_checkbox_value_prop(directives, arg_name)
          || (!modifiers.contains(&"attr")
            && (is_boolean_attr(arg_name)
              || is_model_value_prop(directives, arg_name)
              || is_runtime_only_prop(directives.tag_name, arg_name, context.ns.borrow().ns)));
        if exclude_number && expression.is_number_literal() {
          if let Expression::NumericLiteral(_) = expression {
            Some(expression.take_in(&ast.allocator()))
          } else if let Expression::BigIntLiteral(node) = expression
            && let Some(raw) = node.raw
          {
            Some(Expression::new_big_int_literal(
              SPAN,
              Str::from_str_in(raw.as_str(), ast),
              None,
              ast,
            ))
          } else {
            None
          }
        } else {
          get_text_like_value(expression).map(|value| {
            Expression::new_string_literal(SPAN, Str::from_str_in(value.as_ref(), ast), None, ast)
          })
        }
      }
      JSXAttributeValue::StringLiteral(value) => {
        let content = decode_attr_value(value.value.as_str().unwrap_or_default());
        // Only components: a plain element's static style keeps its string and
        // stays baked into the template.
        if name_string == "style" && directives.is_component && !directives.is_custom_element {
          Some(gen_normalize_style(&content, context))
        } else {
          Some(Expression::new_string_literal(
            SPAN,
            Str::from_cow_in(&content, ast),
            None,
            ast,
          ))
        }
      }
      _ => None,
    } {
      return Some(DirectiveTransformResult::new(
        Expression::StringLiteral(arg),
        value,
        modifier,
      ));
    } else if slot_key && let JSXAttributeValue::ExpressionContainer(container) = value {
      // `transform_key` reads the same node afterwards, so it has to stay
      container
        .expression
        .as_expression()
        .map(|expression| expression.clone_in(ast.allocator()))?
    } else {
      jsx_attribute_value_to_expression(value, ast)?
    }
  } else {
    let value =
      if !directives.is_component && !directives.is_custom_element && is_boolean_attr(arg_name) {
        Expression::new_string_literal(SPAN, "", None, ast)
      } else {
        Expression::new_boolean_literal(SPAN, true, ast)
      };
    return Some(DirectiveTransformResult::new(
      Expression::StringLiteral(arg),
      value,
      modifier,
    ));
  };

  Some(DirectiveTransformResult {
    key: Expression::StringLiteral(arg),
    value,
    to_display_string: false,
    runtime_camelize: false,
    modifier,
    handler: false,
    handler_modifiers: None,
    model: false,
    model_modifiers: None,
  })
}
