use oxc_ast::ast::{Expression, JSXAttribute, JSXElement, Str};
use std::borrow::Cow;

use common::{
  check::{is_constant_node, is_void_tag},
  directive::Directives,
  error::ErrorCodes,
  expression::jsx_attribute_value_to_expression,
  text::{escape_html, get_text_like_value, is_empty_text},
};

use crate::{
  ir::index::{BlockIRNode, GetTextChildIRNode, OperationNode, SetTextIRNode},
  transform::{DirectiveTransformResult, TransformContext, transform_text::foster_parents_text},
};

pub fn transform_v_text<'a>(
  directives: &Directives,
  dir: &'a mut JSXAttribute<'a>,
  node: &mut JSXElement<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  if node.children.iter().any(|c| !is_empty_text(c)) {
    context.options.on_error.as_ref()(ErrorCodes::VTextWithChildren.message(), node.span);
    node.children.clear();
  };

  let exp = if let Some(value) = &mut dir.value
    && let Some(value) = jsx_attribute_value_to_expression(value, context.ast)
  {
    value
  } else {
    context.options.on_error.as_ref()(ErrorCodes::VTextNoExpression.message(), dir.span);
    return None;
  };

  let tag_name = node
    .opening_element
    .name
    .get_identifier_name()
    .map(|name| name.as_str())
    .unwrap_or_default();
  // v-text on void tags do nothing
  if is_void_tag(tag_name) {
    return None;
  }

  if directives.is_component && !directives.is_custom_element {
    return Some(DirectiveTransformResult {
      key: Expression::new_string_literal(
        dir.span,
        Str::new_const("textContent"),
        None,
        context.ast,
      ),
      to_display_string: !(is_constant_node(&exp) || exp.is_function()),
      value: exp,
      modifier: None,
      runtime_camelize: false,
      handler: false,
      handler_modifiers: None,
      model: false,
      model_modifiers: None,
    });
  }

  let literal = get_text_like_value(&exp);
  // The parser foster-parents text other than whitespace in front of the table,
  // so a literal `v-text` on a table part cannot be written into the template
  // string either.
  let foster_parents = foster_parents_text(context);
  if let Some(literal) = literal.filter(|literal| {
    !is_raw_text_container(tag_name) && !(foster_parents && !literal.trim_ascii().is_empty())
  }) {
    *context.children_template.borrow_mut() = vec![escape_html(literal)];
  } else {
    *context.children_template.borrow_mut() = vec![Cow::Borrowed(" ")];
    let parent = context.reference(&mut context_block.dynamic);
    context.register_operation(
      context_block,
      OperationNode::GetTextChild(GetTextChildIRNode {
        get_text_child: true,
        parent,
      }),
      None,
    );
    let element = context.reference(&mut context_block.dynamic);
    context.register_effect(
      context_block,
      context.is_operation(vec![&exp]),
      OperationNode::SetText(SetTextIRNode {
        values: vec![exp],
        element,
        generated: true,
      }),
      None,
      None,
    );
  }
  None
}

fn is_raw_text_container(tag: &str) -> bool {
  matches!(
    tag,
    "iframe" | "noembed" | "noframes" | "noscript" | "script" | "style" | "xmp"
  )
}
