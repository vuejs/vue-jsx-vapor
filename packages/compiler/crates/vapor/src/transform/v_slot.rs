use oxc_ast::ast::{Expression, JSXChild, JSXElement, Str};
use std::mem;

use indexmap::IndexMap;
use napi::{Either, bindgen_prelude::Either4};

use oxc_span::SPAN;

use crate::{
  ir::{
    component::{IRSlotDynamicBasic, IRSlotDynamicConditional, IRSlotType, IRSlots, IRSlotsStatic},
    index::{BlockIRNode, DynamicFlag},
  },
  transform::{TransformContext, v_for::get_for_parse_result},
};
use common::{
  check::{is_custom_element, is_jsx_component},
  directive::{DirectiveNode, Directives, find_prop, resolve_directive},
  error::ErrorCodes,
  expression::jsx_attribute_value_to_expression,
  text::is_empty_text,
};

/// # SAFETY
pub unsafe fn transform_v_slot<'a>(
  directives: &'a mut Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  parent_node: &'a mut JSXChild<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let JSXChild::Element(node) = (unsafe { &mut *context_node }) else {
    return None;
  };

  let node = node as *mut oxc_allocator::Box<JSXElement>;
  let dir = unsafe { &mut *(directives as *mut Directives) }
    .v_slot
    .as_mut()
    .map(|dir| resolve_directive(dir, context.ast));
  let is_component = directives.is_component;
  let is_slot_template = directives.is_template
    && if let JSXChild::Element(parent_node) = parent_node
      && (is_jsx_component(parent_node) || is_custom_element(parent_node))
    {
      true
    } else {
      false
    };

  if is_component && !unsafe { &mut *node }.children.is_empty() {
    return Some(transform_component_slot(
      dir,
      unsafe { &mut *node },
      context,
      context_block,
    ));
  } else if is_slot_template && let Some(dir) = dir {
    return Some(transform_template_slot(
      directives,
      dir,
      context,
      context_block,
    ));
  } else if !is_component && dir.is_some() {
    context.options.on_error.as_ref()(ErrorCodes::VSlotMisplaced.message(), unsafe { &*node }.span);
  }
  None
}

// <Foo v-slot:default>
fn transform_component_slot<'a>(
  dir: Option<DirectiveNode<'a>>,
  node: &'a mut JSXElement<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Box<dyn FnOnce() + 'a> {
  let has_dir = dir.is_some();

  let (arg, exp) = if let Some(DirectiveNode { arg, exp, .. }) = dir {
    (arg, exp)
  } else {
    (None, None)
  };

  let non_slot_template_children_len = node
    .children
    .iter()
    .filter(|n| {
      !is_empty_text(n)
        && if let JSXChild::Element(n) = n {
          find_prop(n, vec!["v-slot"]).is_none()
        } else {
          true
        }
    })
    .count();

  let context_block = context_block as *mut BlockIRNode;
  let exit_block = create_slot_block(exp, context, unsafe { &mut *context_block });

  Box::new(move || {
    let mut slots = mem::take(&mut unsafe { &mut *context_block }.slots);

    let block = exit_block();
    let has_other_slots = !slots.is_empty();
    if has_dir && has_other_slots {
      // already has on-component slot - this is incorrect usage.
      context.options.on_error.as_ref()(ErrorCodes::VSlotMixedSlotUsage.message(), node.span);
      return;
    }

    if non_slot_template_children_len > 0 {
      if has_static_slot(&slots, "default") {
        context.options.on_error.as_ref()(
          ErrorCodes::VSlotExtraneousDefaultSlotChildren.message(),
          node.span,
        );
      } else {
        register_slot(&mut slots, arg, block, context);
        unsafe { &mut *context_block }.slots = slots;
      }
    } else if has_other_slots {
      unsafe { &mut *context_block }.slots = slots
    }
  })
}

// <template v-slot:foo>
fn transform_template_slot<'a>(
  directives: &'a mut Directives<'a>,
  dir: DirectiveNode<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Box<dyn FnOnce() + 'a> {
  let ast = context.ast;
  let _context_block = context_block as *mut BlockIRNode;
  let dynamic = &mut context_block.dynamic;
  dynamic.flags |= DynamicFlag::NonTemplate as i32;

  let DirectiveNode { arg, exp, .. } = dir;
  let exit_block = create_slot_block(exp, context, context_block);

  let for_parse_result = if let Some(v_for) = directives.v_for.as_mut() {
    get_for_parse_result(v_for, context)
  } else {
    None
  };
  let key_prop = if for_parse_result.is_some()
    && let Some(key_prop) = directives.key.as_mut()
    && let Some(value) = key_prop.value.as_mut()
  {
    context.seen.borrow_mut().insert(key_prop.span.start);
    jsx_attribute_value_to_expression(value, context.ast)
  } else {
    None
  };
  let v_if_dir = directives
    .v_if
    .as_mut()
    .map(|v_if| resolve_directive(v_if, context.ast));
  let v_else_dir = directives
    .v_else
    .as_mut()
    .or(directives.v_else_if.as_mut())
    .map(|v_else| resolve_directive(v_else, context.ast));

  Box::new(move || {
    let slots = &mut unsafe { &mut *_context_block }.slots;
    let block = exit_block();
    let name = arg.unwrap_or(Expression::new_string_literal(SPAN, "default", None, ast));
    if v_if_dir.as_ref().is_none_or(|v_if| v_if.exp.is_none())
      && v_else_dir.is_none()
      && for_parse_result.is_none()
    {
      let slot_name = if let Expression::StringLiteral(arg) = &name {
        arg.value.as_str().unwrap_or_default()
      } else {
        "default"
      };
      if !slot_name.is_empty() && has_static_slot(slots, slot_name) {
        context.options.on_error.as_ref()(ErrorCodes::VSlotDuplicateSlotNames.message(), dir.span)
      } else {
        register_slot(slots, Some(name), block, context);
      }
    } else if let Some(v_if_dir) = v_if_dir
      && let Some(condition) = v_if_dir.exp
    {
      slots.push(Either4::C(IRSlotDynamicConditional {
        slot_type: IRSlotType::CONDITIONAL,
        condition,
        negative: None,
        positive: IRSlotDynamicBasic {
          slot_type: IRSlotType::DYNAMIC,
          name,
          _fn: block,
          _loop: None,
          key_prop: None,
        },
      }));
    } else if let Some(v_else_dir) = v_else_dir {
      if let Some(last_slot) = slots.last_mut()
        && let Either4::C(v_if_slot) = last_slot
      {
        let positive = IRSlotDynamicBasic {
          slot_type: IRSlotType::DYNAMIC,
          name,
          _fn: block,
          _loop: None,
          key_prop: None,
        };
        let negative = if let Some(exp) = v_else_dir.exp {
          Either::B(IRSlotDynamicConditional {
            slot_type: IRSlotType::CONDITIONAL,
            condition: exp,
            positive,
            negative: None,
          })
        } else {
          Either::A(positive)
        };
        set_slot(v_if_slot, negative);
      } else {
        context.options.on_error.as_ref()(ErrorCodes::VElseNoAdjacentIf.message(), v_else_dir.span)
      }
    } else if let Some(for_parse_result) = for_parse_result
      && for_parse_result.source.is_some()
    {
      slots.push(Either4::B(IRSlotDynamicBasic {
        slot_type: IRSlotType::DYNAMIC,
        name,
        _fn: block,
        _loop: Some(for_parse_result),
        key_prop,
      }))
    }
  })
}

fn set_slot<'a>(
  v_if_slot: &mut IRSlotDynamicConditional<'a>,
  slot: Either<IRSlotDynamicBasic<'a>, IRSlotDynamicConditional<'a>>,
) {
  if let Some(Either::B(negative)) = v_if_slot.negative.as_mut().map(|a| a.as_mut()) {
    set_slot(negative, slot)
  } else {
    v_if_slot.negative = Some(Box::new(slot));
  }
}

fn register_slot<'a>(
  slots: &mut Vec<IRSlots<'a>>,
  name: Option<Expression<'a>>,
  block: BlockIRNode<'a>,
  _context: &TransformContext<'a>,
) {
  let is_static = if let Some(name) = &name {
    matches!(name, Expression::StringLiteral(_))
  } else {
    true
  };
  if is_static {
    if slots.is_empty()
      || slots
        .last()
        .is_some_and(|last_slot| !matches!(last_slot, Either4::A(_)))
    {
      slots.push(Either4::A(IRSlotsStatic {
        slot_type: IRSlotType::STATIC,
        slots: IndexMap::new(),
      }));
    }
    if let Some(Either4::A(slot)) = slots.last_mut() {
      slot.slots.insert(
        if let Some(Expression::StringLiteral(name)) = &name {
          name
            .value
            .as_arena_str()
            .unwrap_or_else(|| Str::new_const("default"))
        } else {
          Str::new_const("default")
        },
        block,
      );
    }
  } else {
    slots.push(Either4::B(IRSlotDynamicBasic {
      slot_type: IRSlotType::DYNAMIC,
      name: name.unwrap(),
      _fn: block,
      _loop: None,
      key_prop: None,
    }));
  }
}

fn has_static_slot(slots: &Vec<IRSlots>, name: &str) -> bool {
  slots.iter().any(|slot| match slot {
    Either4::A(static_slot) => {
      matches!(static_slot.slot_type, IRSlotType::STATIC) && static_slot.slots.get(name).is_some()
    }
    _ => false,
  })
}

fn create_slot_block<'a>(
  props: Option<Expression<'a>>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Box<dyn FnOnce() -> BlockIRNode<'a> + 'a> {
  let mut block = BlockIRNode::new();
  block.props = props;

  context.enter_block(context_block, block, false)
}
