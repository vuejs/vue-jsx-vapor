use common::{ast::get_first_child, directive::find_prop};
use oxc_ast::ast::{JSXAttributeItem, JSXAttributeName, JSXChild, JSXElement};
use oxc_span::SPAN;

use crate::transform::TransformContext;

pub fn transform_transition<'a>(node: &mut JSXElement<'a>, context: &'a TransformContext<'a>) {
  let ast = context.ast;
  // check if it's s single child w/ v-show
  // if yes, inject "persisted: true" to the transition props
  if let Some(child) = get_first_child(&node.children)
    && let JSXChild::Element(child) = child
    && find_prop(child, vec!["v-show"]).is_some()
    && find_prop(child, vec!["v-if"]).is_none()
  {
    node
      .opening_element
      .attributes
      .push(JSXAttributeItem::new_attribute(
        SPAN,
        JSXAttributeName::new_identifier(SPAN, "persisted", ast),
        None,
        ast,
      ));
  }
}
