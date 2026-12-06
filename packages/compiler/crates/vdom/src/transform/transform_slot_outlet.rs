use common::{
  directive::Directives, error::ErrorCodes, expression::gen_getter, text::is_empty_text,
};
use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::{Expression, JSXChild, JSXClosingFragment, JSXElement, JSXOpeningFragment, Str};

use oxc_span::{GetSpan, SPAN};

use crate::{
  ast::NodeTypes,
  transform::{
    TransformContext,
    transform_element::{PropsResult, build_props},
  },
};

/// # SAFETY
pub unsafe fn transform_slot_outlet<'a>(
  directives: &mut Directives<'a>,
  is_slots: bool,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) {
  let JSXChild::Element(node) = (unsafe { &mut *context_node }) else {
    return;
  };

  for value in &mut context.options.slot_scopes.borrow_mut().values_mut() {
    value.forwarded = true;
  }

  let ast = context.ast;
  let node_span = node.span;
  let (slot_name, slot_props) = process_slot_outlet(
    directives,
    unsafe { &mut *(node.as_mut() as *mut _) },
    is_slots,
    context,
  );

  let expression = NodeTypes::CacheExpression(Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_renderSlot"), ast),
      ast,
    ),
    None,
    ArenaVec::from_iter_in(
      [
        Some(
          Expression::new_identifier(
            SPAN,
            {
              *context.has_slot.borrow_mut() = true;
              "_slots"
            },
            ast,
          )
          .into(),
        ),
        Some(slot_name.into()),
        if let Some(slot_props) = slot_props {
          Some(slot_props.into())
        } else if !node.children.is_empty() {
          Some(Expression::new_object_expression(SPAN, ArenaVec::new_in(ast), ast).into())
        } else {
          None
        },
        if !is_slots
          && node
            .children
            .iter()
            .filter(|child| !is_empty_text(child))
            .count()
            != 0
        {
          let mut fragment = JSXChild::new_fragment(
            node_span,
            JSXOpeningFragment::new(SPAN, ast),
            node.children.take_in(&context.allocator),
            JSXClosingFragment::new(SPAN, ast),
            ast,
          );
          unsafe {
            context.transform_node(&mut fragment, Some(&mut *context_node));
          }
          let codegen_map = &mut context.codegen_map.borrow_mut();
          if let Some(NodeTypes::VNodeCall(mut vnode_call)) = codegen_map.remove(&node_span) {
            Some(
              gen_getter(
                if let Some(children) = vnode_call.children.take() {
                  context.gen_node_list(children, codegen_map)
                } else {
                  Expression::new_null_literal(SPAN, ast)
                },
                ast,
              )
              .into(),
            )
          } else {
            None
          }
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
  ));

  context
    .codegen_map
    .borrow_mut()
    .insert(node_span, expression);
}

fn process_slot_outlet<'a>(
  directives: &mut Directives<'a>,
  node: &'a mut JSXElement<'a>,
  is_slots: bool,
  context: &'a TransformContext<'a>,
) -> (Expression<'a>, Option<Expression<'a>>) {
  let ast = context.ast;
  let mut slot_name = Expression::new_string_literal(
    SPAN,
    if is_slots {
      directives
        .tag_name
        .split("slots.")
        .nth(1)
        .unwrap_or("default")
    } else {
      "default"
    },
    None,
    ast,
  );
  let mut slot_props = None;

  let props = &mut node.opening_element.attributes;
  if !props.is_empty() {
    let PropsResult {
      props,
      directives,
      mut name_prop,
      ..
    } = build_props(directives, node, context, false, true);
    if let Some(name_prop) = &mut name_prop
      && let Some(value) = &mut name_prop.value
      && !is_slots
      && let Some(expression) = context.jsx_attribute_value_to_expression(value)
    {
      slot_name = expression;
    }
    slot_props = props;

    if let Some(directives) = directives
      && !directives.elements.is_empty()
    {
      context.options.on_error.as_ref()(
        ErrorCodes::VSlotUnexpectedDirectiveOnSlotOutlet.message(),
        directives.elements.first().unwrap().span(),
      );
    }
  }

  (slot_name, slot_props)
}
