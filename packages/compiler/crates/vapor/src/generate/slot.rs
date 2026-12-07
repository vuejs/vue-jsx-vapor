use oxc_allocator::{ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::{
  AssignmentOperator, AssignmentTarget, BindingPattern, Expression, FormalParameter,
  FormalParameterKind, FormalParameters, IdentifierName, IdentifierReference, LogicalOperator,
  MemberExpression, ObjectPropertyKind, PropertyKey, Str,
};
use std::borrow::Cow;

use indexmap::IndexMap;
use napi::bindgen_prelude::{Either, Either4};

use oxc_span::{GetSpan, SPAN};

use crate::{
  generate::{
    CodegenContext,
    block::{gen_block, mark_slot_root_operations},
    expression::gen_expression,
  },
  ir::{
    component::{IRSlotDynamicBasic, IRSlotDynamicConditional, IRSlots},
    index::{BlockIRNode, IRFor},
  },
};

use common::{check::is_simple_identifier, expression::gen_getter, patch_flag::VaporSlotStability};

impl<'a> CodegenContext<'a> {
  /// Name for the nth cached slot function (`_s`, `_s1`, ...). Only needs to be
  /// unique among these locals, which share the render scope.
  fn next_slot_name(&self) -> String {
    let mut index = self.slot_index.borrow_mut();
    let name = if *index == 0 {
      "_s".to_string()
    } else {
      format!("_s{index}")
    };
    *index += 1;
    name
  }
}

pub fn gen_raw_slots<'a>(
  mut slots: Vec<IRSlots<'a>>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  slot_declarations: &mut Vec<String>,
) -> Option<Expression<'a>> {
  if slots.is_empty() {
    return None;
  }
  // like vdom's `createSlots()`, v-if / v-for slots override unconditional
  // ones whatever the source order, so they go last (dynamic slots resolve
  // from the end)
  slots.sort_by_key(|slot| match slot {
    Either4::A(_) => 0,
    Either4::C(_) => 2,
    _ => 1,
  });
  if let Either4::A(_) = &slots[0] {
    let mut static_slots = slots.remove(0);
    if let Either4::A(static_slots) = &mut static_slots
      && static_slots.slots.len() == 1
      && slots.is_empty()
      && let Some(default_slot) = static_slots.slots.shift_remove("default")
    {
      return Some(gen_slot_block_with_props(
        default_slot,
        context,
        context_block,
        true,
      ));
    }
    // single static slot
    if let Either4::A(static_slots) = static_slots {
      Some(gen_static_slots(
        static_slots.slots,
        context,
        context_block,
        if !slots.is_empty() { Some(slots) } else { None },
        slot_declarations,
      ))
    } else {
      None
    }
  } else {
    Some(gen_static_slots(
      IndexMap::new(),
      context,
      context_block,
      Some(slots),
      slot_declarations,
    ))
  }
}

fn gen_static_slots<'a>(
  mut slots: IndexMap<Str<'a>, BlockIRNode<'a>>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  dynamic_slots: Option<Vec<IRSlots<'a>>>,
  slot_declarations: &mut Vec<String>,
) -> Expression<'a> {
  let ast = context.ast;
  let mut properties = ArenaVec::new_in(ast);
  let context_block = context_block as *mut BlockIRNode;
  for name in slots.keys().cloned().collect::<Vec<_>>() {
    let oper = slots.shift_remove(&name).unwrap();
    let name = if is_simple_identifier(&name) {
      name.as_str()
    } else {
      &format!("\"{}\"", name)
    };
    properties.push(ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, Str::from_str_in(name, ast), ast),
      gen_slot_block_with_props(oper, context, unsafe { &mut *context_block }, true),
      false,
      ast,
    ))
  }
  if let Some(mut dynamic_slots) = dynamic_slots {
    if dynamic_slots.len() == 1
      && let Some(Either4::D(slot)) = dynamic_slots.get_mut(0)
      && let Expression::ObjectExpression(slots) = &mut slot.slots
      && slots.properties.len() == 1
      && let Some(ObjectPropertyKind::ObjectProperty(prop)) = slots.properties.get_mut(0)
      && prop.key.is_specific_id("default")
      && prop.value.is_function()
    {
      return gen_expression(prop.value.take_in(&ast.allocator()), context, None, false);
    }
    properties.push(ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, Str::new_const("$"), ast),
      gen_dynamic_slots(
        dynamic_slots,
        context,
        unsafe { &mut *context_block },
        slot_declarations,
      ),
      false,
      ast,
    ));
  }
  Expression::new_object_expression(SPAN, properties, ast)
}

fn gen_dynamic_slots<'a>(
  slots: Vec<IRSlots<'a>>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  slot_declarations: &mut Vec<String>,
) -> Expression<'a> {
  let ast = context.ast;
  let mut elements = ArenaVec::new_in(ast);
  let context_block = context_block as *mut BlockIRNode;
  for slot in slots {
    elements.push(match slot {
      Either4::A(slot) => gen_static_slots(
        slot.slots,
        context,
        unsafe { &mut *context_block },
        None,
        slot_declarations,
      )
      .into(),
      Either4::B(slot) => gen_dynamic_slot(
        slot,
        context,
        unsafe { &mut *context_block },
        slot_declarations,
      )
      .into(),
      Either4::C(slot) => gen_conditional_slot(
        slot,
        context,
        unsafe { &mut *context_block },
        true,
        slot_declarations,
      )
      .into(),
      Either4::D(slot) => {
        let expression = gen_expression(slot.slots, context, None, false);
        if slot.dynamic {
          gen_getter(
            Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(context.options.helper("_normalizeVaporSlots"), ast),
                ast,
              ),
              None,
              ArenaVec::from_value_in(expression.into(), ast),
              false,
              ast,
            ),
            ast,
          )
          .into()
        } else {
          expression.into()
        }
      }
    })
  }
  Expression::new_array_expression(SPAN, elements, ast)
}

fn gen_dynamic_slot<'a>(
  slot: IRSlotDynamicBasic<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  slot_declarations: &mut Vec<String>,
) -> Expression<'a> {
  if slot._loop.is_none() {
    gen_basic_dynamic_slot(slot, context, context_block, slot_declarations)
  } else {
    gen_loop_slot(slot, context, context_block)
  }
}

fn gen_basic_dynamic_slot<'a>(
  slot: IRSlotDynamicBasic<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  slot_declarations: &mut Vec<String>,
) -> Expression<'a> {
  let ast = context.ast;
  let slot_name = context.next_slot_name();
  // Cache the function lazily in the component's scope, so a recomputing slot
  // list keeps handing the runtime the same function reference.
  slot_declarations.push(slot_name.clone());
  Expression::new_object_expression(
    SPAN,
    ArenaVec::from_array_in(
      [
        ObjectPropertyKind::new_object_property(
          SPAN,
          PropertyKey::new_static_identifier(SPAN, Str::new_const("name"), ast),
          gen_expression(slot.name, context, None, false),
          false,
          ast,
        ),
        ObjectPropertyKind::new_object_property(
          SPAN,
          PropertyKey::new_static_identifier(SPAN, Str::new_const("fn"), ast),
          Expression::new_logical_expression(
            SPAN,
            Expression::new_identifier(SPAN, Str::from_str_in(&slot_name, ast), ast),
            LogicalOperator::Or,
            Expression::new_parenthesized_expression(
              SPAN,
              Expression::new_assignment_expression(
                SPAN,
                AssignmentOperator::Assign,
                AssignmentTarget::AssignmentTargetIdentifier(IdentifierReference::boxed(
                  SPAN,
                  Str::from_str_in(&slot_name, ast),
                  ast,
                )),
                gen_slot_block_with_props(slot._fn, context, context_block, false),
                ast,
              ),
              ast,
            ),
            ast,
          ),
          false,
          ast,
        ),
      ],
      ast,
    ),
    ast,
  )
}

fn gen_loop_slot<'a>(
  slot: IRSlotDynamicBasic<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  let IRSlotDynamicBasic {
    name,
    _fn,
    _loop,
    key_prop,
    ..
  } = slot;
  let IRFor {
    mut value,
    mut key,
    mut index,
    source,
  } = _loop.unwrap();
  let key_span = key.as_ref().map(|key| key.span()).unwrap_or(SPAN);
  let index_span = index.as_ref().map(|index| index.span()).unwrap_or(SPAN);
  let (raw_key, raw_index) = (
    key
      .as_ref()
      .map(|_| key_span.source_text(context.source_text)),
    index
      .as_ref()
      .map(|_| index_span.source_text(context.source_text)),
  );

  let source = gen_getter(gen_expression(source.unwrap(), context, None, false), ast);

  let (depth, exit_scope) = context.enter_scope();
  let item_var = format!("_for_item{depth}");
  let mut id_map = context.parse_value_destructure(
    value.as_mut(),
    MemberExpression::new_static_member_expression(
      SPAN,
      Expression::new_identifier(SPAN, Str::from_str_in(&item_var, ast), ast),
      IdentifierName::new(SPAN, "value", ast),
      false,
      ast,
    )
    .into(),
  );
  // createForSlots reads this callback's arity to decide which refs to create.
  let mut render_params = ArenaVec::from_value_in(
    FormalParameter::new_plain(
      SPAN,
      BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&item_var, ast), ast),
      ast,
    ),
    ast,
  );
  if key.is_some() {
    let key_var = format!("_for_key{depth}");
    id_map.extend(
      context.parse_value_destructure(
        key.as_mut(),
        MemberExpression::new_static_member_expression(
          SPAN,
          Expression::new_identifier(SPAN, Str::from_str_in(&key_var, ast), ast),
          IdentifierName::new(SPAN, "value", ast),
          false,
          ast,
        )
        .into(),
      ),
    );
    render_params.push(FormalParameter::new_plain(
      SPAN,
      BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&key_var, ast), ast),
      ast,
    ));
  } else if raw_index.is_some() {
    render_params.push(FormalParameter::new_plain(
      SPAN,
      BindingPattern::new_binding_identifier(SPAN, "_", ast),
      ast,
    ));
  }
  if index.is_some() {
    let index_var = format!("_for_index{depth}");
    id_map.extend(
      context.parse_value_destructure(
        index.as_mut(),
        MemberExpression::new_static_member_expression(
          SPAN,
          Expression::new_identifier(SPAN, Str::from_str_in(&index_var, ast), ast),
          IdentifierName::new(SPAN, "value", ast),
          false,
          ast,
        )
        .into(),
      ),
    );
    render_params.push(FormalParameter::new_plain(
      SPAN,
      BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&index_var, ast), ast),
      ast,
    ));
  }
  let render_slot = context.with_id(
    || gen_slot_block_with_props(_fn, context, context_block, false),
    id_map,
  );
  let render_slot = Expression::new_arrow_function_expression(
    SPAN,
    false,
    None,
    FormalParameters::boxed(
      SPAN,
      FormalParameterKind::ArrowFormalParameters,
      render_params,
      None,
      ast,
    ),
    None,
    (render_slot).into(),
    ast,
  );
  exit_scope();

  let raw_item_var = format!("_for_raw_item{depth}");
  let raw_key_var = format!("_for_raw_key{depth}");
  let raw_index_var = format!("_for_raw_index{depth}");
  let build_raw_id_map = |value: Option<&mut Expression<'a>>,
                          key: Option<&mut Expression<'a>>,
                          index: Option<&mut Expression<'a>>| {
    let mut id_map = context.parse_value_destructure(
      value,
      Expression::new_identifier(SPAN, Str::from_str_in(&raw_item_var, ast), ast),
    );
    id_map.extend(context.parse_value_destructure(
      key,
      Expression::new_identifier(SPAN, Str::from_str_in(&raw_key_var, ast), ast),
    ));
    id_map.extend(context.parse_value_destructure(
      index,
      Expression::new_identifier(SPAN, Str::from_str_in(&raw_index_var, ast), ast),
    ));
    id_map
  };
  let raw_params = || {
    let mut params = ArenaVec::from_value_in(
      FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&raw_item_var, ast), ast),
        ast,
      ),
      ast,
    );
    if raw_key.is_some() {
      params.push(FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&raw_key_var, ast), ast),
        ast,
      ));
    } else if raw_index.is_some() {
      params.push(FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(SPAN, "_", ast),
        ast,
      ));
    }
    if raw_index.is_some() {
      params.push(FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&raw_index_var, ast), ast),
        ast,
      ));
    }
    params
  };
  let name = context.with_id(
    || gen_expression(name, context, None, false),
    build_raw_id_map(value.as_mut(), key.as_mut(), index.as_mut()),
  );
  let get_name = Expression::new_arrow_function_expression(
    SPAN,
    false,
    None,
    FormalParameters::boxed(
      SPAN,
      FormalParameterKind::ArrowFormalParameters,
      raw_params(),
      None,
      ast,
    ),
    None,
    (name).into(),
    ast,
  );
  let get_key = key_prop.map(|key_prop| {
    let key_prop = context.with_id(
      || gen_expression(key_prop, context, None, false),
      build_raw_id_map(value.as_mut(), key.as_mut(), index.as_mut()),
    );
    Expression::new_arrow_function_expression(
      SPAN,
      false,
      None,
      FormalParameters::boxed(
        SPAN,
        FormalParameterKind::ArrowFormalParameters,
        raw_params(),
        None,
        ast,
      ),
      None,
      (key_prop).into(),
      ast,
    )
  });

  Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_createForSlots"), ast),
      ast,
    ),
    None,
    ArenaVec::from_iter_in(
      [
        Some(source.into()),
        Some(render_slot.into()),
        Some(get_name.into()),
        get_key.map(|get_key| get_key.into()),
      ]
      .into_iter()
      .flatten(),
      ast,
    ),
    false,
    ast,
  )
}

fn gen_conditional_slot<'a>(
  slot: IRSlotDynamicConditional<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  with_function: bool,
  slot_declarations: &mut Vec<String>,
) -> Expression<'a> {
  let ast = context.ast;
  let IRSlotDynamicConditional {
    condition,
    positive,
    negative,
    ..
  } = slot;
  let context_block = context_block as *mut BlockIRNode;

  let expression = Expression::new_conditional_expression(
    SPAN,
    gen_expression(condition, context, None, false),
    gen_dynamic_slot(
      positive,
      context,
      unsafe { &mut *context_block },
      slot_declarations,
    ),
    if let Some(negative) = negative {
      match *negative {
        Either::A(negative) => gen_dynamic_slot(
          negative,
          context,
          unsafe { &mut *context_block },
          slot_declarations,
        ),
        Either::B(negative) => gen_conditional_slot(
          negative,
          context,
          unsafe { &mut *context_block },
          false,
          slot_declarations,
        ),
      }
    } else {
      Expression::new_identifier(SPAN, "undefined", ast)
    },
    ast,
  );

  if with_function {
    gen_getter(expression, ast)
  } else {
    expression
  }
}

fn gen_slot_block_with_props<'a>(
  mut oper: BlockIRNode<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  emit_non_stable_flag: bool,
) -> Expression<'a> {
  let mut props_name = Cow::Borrowed("");
  let mut props_loc = SPAN;
  let mut props_ast = None;
  let mut exit_scope = None;

  if let Some(props) = oper.props.as_mut() {
    props_loc = props.span();
    match props.without_parentheses().get_inner_expression() {
      Expression::ObjectExpression(_) => {
        props_ast = Some(props);
        let scope = context.enter_scope();
        props_name = Cow::Owned(format!("_slotProps{}", context.next_slot_props_index()));
        exit_scope = Some(scope.1);
      }
      // `v-slot="{ a } = { a: 1 }"`: the props pattern carries its own default,
      // so it destructures like an object expression does
      Expression::AssignmentExpression(assign)
        if matches!(
          &assign.left,
          AssignmentTarget::ObjectAssignmentTarget(_) | AssignmentTarget::ArrayAssignmentTarget(_)
        ) =>
      {
        props_ast = Some(props);
        let scope = context.enter_scope();
        props_name = Cow::Owned(format!("_slotProps{}", context.next_slot_props_index()));
        exit_scope = Some(scope.1);
      }
      Expression::Identifier(props) => {
        props_name = Cow::Borrowed(props.name.as_str());
      }
      _ => {}
    }
  }

  let ast = context.ast;
  let id_map = context.parse_value_destructure(
    props_ast,
    Expression::new_identifier(SPAN, Str::from_str_in(&props_name, ast), ast),
  );

  let ast = context.ast;
  let has_stable_root = mark_slot_root_operations(&mut oper, context);
  let exit_slot_block = context.enter_slot_block();
  let mut block_fn = context.with_id(
    || {
      gen_block(
        oper,
        context,
        context_block,
        if props_name.is_empty() {
          ArenaVec::new_in(ast)
        } else {
          ArenaVec::from_value_in(
            FormalParameter::new_plain(
              SPAN,
              BindingPattern::new_binding_identifier(
                props_loc,
                Str::from_str_in(&props_name, ast),
                ast,
              ),
              ast,
            ),
            ast,
          )
        },
      )
    },
    id_map,
  );
  // Dynamic slot sources keep rawSlots.$, so runtime stays conservative.
  if emit_non_stable_flag && !has_stable_root {
    block_fn = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_extend"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          block_fn.into(),
          Expression::new_object_expression(
            SPAN,
            ArenaVec::from_value_in(
              ObjectPropertyKind::new_object_property(
                SPAN,
                PropertyKey::new_static_identifier(SPAN, "_", ast),
                Expression::new_numeric_literal(
                  SPAN,
                  VaporSlotStability::NonStable as i32 as f64,
                  None,
                  ast,
                ),
                false,
                ast,
              ),
              ast,
            ),
            ast,
          )
          .into(),
        ],
        ast,
      ),
      false,
      ast,
    )
  }
  exit_slot_block();
  if let Some(exit_scope) = exit_scope {
    exit_scope();
  };

  block_fn
}
