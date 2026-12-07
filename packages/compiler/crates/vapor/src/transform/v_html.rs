use common::{
  directive::Directives, error::ErrorCodes, expression::jsx_attribute_value_to_expression,
  text::is_empty_text,
};
use oxc_ast::ast::{Expression, JSXAttribute, JSXElement, Str};

use crate::{
  ir::index::{BlockIRNode, OperationNode, SetHtmlIRNode},
  transform::{DirectiveTransformResult, TransformContext},
};

pub fn transform_v_html<'a>(
  directives: &Directives,
  dir: &'a mut JSXAttribute<'a>,
  node: &mut JSXElement<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  let exp = if let Some(value) = &mut dir.value
    && let Some(value) = jsx_attribute_value_to_expression(value, context.ast)
  {
    value
  } else {
    context.options.on_error.as_ref()(ErrorCodes::VHtmlNoExpression.message(), dir.span);
    return None;
  };

  if node.children.iter().any(|c| !is_empty_text(c)) {
    context.options.on_error.as_ref()(ErrorCodes::VHtmlWithChildren.message(), node.span);
    node.children.clear();
  }

  if directives.is_component && !directives.is_custom_element {
    return Some(DirectiveTransformResult::new(
      Expression::new_string_literal(dir.span, Str::new_const("innerHTML"), None, context.ast),
      exp,
      None,
    ));
  }

  let element = context.reference(&mut context_block.dynamic);
  context.register_effect(
    context_block,
    context.is_operation(vec![&exp]),
    OperationNode::SetHtml(SetHtmlIRNode {
      set_html: true,
      element,
      value: exp,
    }),
    None,
    None,
  );
  None
}
