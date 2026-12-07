use common::{check::is_void_tag, error::ErrorCodes, text::is_empty_text};
use napi::Either;
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  Expression, JSXAttribute, JSXAttributeValue, JSXElement, ObjectPropertyKind, PropertyKey, Str,
};

use oxc_span::{GetSpan, SPAN};

use crate::transform::{
  DirectiveTransformResult, TransformContext, cache_static::get_constant_type,
};

pub fn transform_v_text<'a>(
  dir: &'a mut JSXAttribute<'a>,
  node: &JSXElement,
  context: &'a TransformContext<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  let mut has_jsx = false;
  let exp = if let Some(value) = dir.value.as_mut() {
    if let JSXAttributeValue::ExpressionContainer(value) = value
      && let Some(value) = value.expression.as_expression_mut()
    {
      let result = context.process_expression(value);
      has_jsx = result.3;
      Some(result.0)
    } else {
      context.jsx_attribute_value_to_expression(value)
    }
  } else {
    None
  };

  let Some(exp) = exp else {
    context.options.on_error.as_ref()(ErrorCodes::VTextNoExpression.message(), dir.span);
    return None;
  };

  if node.children.iter().any(|c| !is_empty_text(c)) {
    context.options.on_error.as_ref()(ErrorCodes::VTextWithChildren.message(), node.span);
    return None;
  };

  // v-text on void tags do nothing
  if let Some(name) = &node.opening_element.name.get_identifier_name()
    && is_void_tag(name)
  {
    return None;
  }

  let ast = context.ast;
  Some(DirectiveTransformResult {
    props: vec![ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(dir.span(), "textContent", ast),
      if get_constant_type(
        Either::B(&exp),
        context,
        &mut context.codegen_map.borrow_mut(),
      ) as i32
        > 1
      {
        exp
      } else {
        Expression::new_call_expression(
          exp.span(),
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_toDisplayString"), ast),
            ast,
          ),
          None,
          ArenaVec::from_value_in(exp.into(), ast),
          false,
          ast,
        )
      },
      false,
      ast,
    )],
    runtime: None,
    has_jsx,
  })
}
