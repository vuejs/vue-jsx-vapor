use napi::{Either, bindgen_prelude::Either3};
use oxc_allocator::{GetAllocator, TakeIn};
use oxc_ast::ast::{Expression, JSXChild, JSXClosingFragment, JSXElement, JSXOpeningFragment, Str};
use oxc_str::JSStr;

use oxc_span::SPAN;

use crate::{
  ir::index::{BlockIRNode, DynamicFlag, OperationNode, SlotOutletIRNode},
  transform::{GetIndex, GetOrder, TransformContext, transform_element::build_props},
};
use common::{
  directive::Directives, expression::jsx_attribute_value_to_expression, patch_flag::VaporSlotFlags,
  text::is_empty_text,
};

/// # SAFETY
pub unsafe fn transform_slot_outlet<'a>(
  directives: &Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  get_effect_order: GetOrder<'a>,
  get_operation_index: GetIndex<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let JSXChild::Element(node) = (unsafe { &mut *context_node }) else {
    unreachable!()
  };
  let id = context.reference(&mut context_block.dynamic);
  let context_block_ptr = context_block as *mut _;
  context_block.dynamic.flags =
    context_block.dynamic.flags | DynamicFlag::Insert as i32 | DynamicFlag::NonTemplate as i32;

  let mut slot_name = None;
  let props = &mut node.opening_element.attributes;
  let mut ir_props = vec![];
  if !props.is_empty() {
    let props_result = build_props(
      directives,
      unsafe { &mut *(node.as_mut() as *mut _) },
      context,
      unsafe { &mut *context_block_ptr },
      true,
      true,
      get_effect_order,
      get_operation_index,
    );
    match props_result.props {
      Either::A(props) => {
        ir_props = props;
      }
      Either::B(mut props) => {
        for prop in &mut props {
          let Expression::StringLiteral(key) = &prop.key else {
            continue;
          };
          let normalize = match key.value.as_str().unwrap_or_default() {
            "class" => "class",
            "style" => "style",
            _ => continue,
          };
          if prop.handler || prop.modifier.is_some() {
            continue;
          }
          if prop.values.len() == 1
            && let Expression::StringLiteral(value) = &mut prop.values[0]
          {
            if normalize == "class" {
              value.value =
                JSStr::from_str_in(value.value.as_str().unwrap_or_default().trim(), context.ast);
              value.raw = None;
            }
          } else {
            prop.normalize = Some(normalize);
          }
        }
        ir_props = vec![Either3::A(props)];
      }
    }

    if let Some(name_prop) = props_result.name_prop
      && let Some(value) = &mut name_prop.value
    {
      slot_name = jsx_attribute_value_to_expression(value, context.ast)
    }
  }

  // the outlet is a fragment boundary: the component or slot root must not
  // propagate into the fallback through the transparent `<template>` wrapper
  // below
  let parent_is_slot_root = context.is_slot_root.replace(false);
  let exit_block = create_fallback(node, context_node, context, unsafe {
    &mut *context_block_ptr
  });

  Some(Box::new(move || {
    *context.is_slot_root.borrow_mut() = parent_is_slot_root;
    let fallback = exit_block.map(|exit_block| exit_block());
    let mut flags = 0;
    if *context.in_v_once.borrow() {
      flags |= VaporSlotFlags::Once as i32;
    }
    context_block.dynamic.operation = Some(Box::new(OperationNode::SlotOutlet(SlotOutletIRNode {
      id,
      name: slot_name.unwrap_or(Expression::new_string_literal(
        SPAN,
        Str::new_const("default"),
        None,
        context.ast,
      )),
      props: ir_props,
      fallback,
      flags,
      parent: None,
      anchor: None,
      append_index: None,
      operation_index: Some(*context.operation_index.borrow()),
      effect_index: Some(*context.order.borrow()),
    })));
  }))
}

fn create_fallback<'a>(
  node: &mut JSXElement<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Option<Box<dyn FnOnce() -> BlockIRNode<'a> + 'a>> {
  if node
    .children
    .iter()
    .filter(|child| !is_empty_text(child))
    .count()
    == 0
  {
    return None;
  }

  let ast = context.ast;
  *unsafe { &mut *context_node } = JSXChild::new_fragment(
    SPAN,
    JSXOpeningFragment::new(SPAN, ast),
    node.children.take_in(&ast.allocator()),
    JSXClosingFragment::new(SPAN, ast),
    ast,
  );

  let fallback = BlockIRNode::new();
  Some(context.enter_block(context_block, fallback, false))
}
