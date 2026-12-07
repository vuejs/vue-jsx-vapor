use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::{
  Argument, ArrayExpressionElement, ArrowFunctionBody, BindingPattern, ConditionalExpression,
  Expression, FormalParameter, FormalParameterKind, FormalParameters, JSXAttributeValue, JSXChild,
  JSXElement, ObjectPropertyKind, PropertyKey, Statement, Str,
};
use rustc_hash::FxHashSet as HashSet;

use common::{
  check::is_simple_identifier,
  directive::{Directives, resolve_directive},
  error::ErrorCodes,
  expression::gen_getter,
  options::SlotScope,
  patch_flag::SlotFlags,
};
use napi::Either;

use oxc_span::{GetSpan, SPAN};

use crate::{
  ast::{ForNode, VNodeCallChildren},
  transform::{
    TransformContext,
    cache_static::cache_static_children,
    stringify_static::NsContext,
    utils::is_dynamic_slots_component,
    v_for::{create_for_loop_params, get_for_parse_result},
    v_if::get_parent_condition,
  },
};

/// # SAFETY
// A NodeTransform that:
// 1. Tracks scope identifiers for scoped slots so that they don't get prefixed
//    by transformExpression. This is only applied in non-browser builds with
//    { prefixIdentifiers: true }.
// 2. Track v-slot depths so that we know a slot is inside another slot.
//    Note the exit callback is executed before buildSlots() on the same node,
//    so only nested slots see positive numbers.
pub unsafe fn track_slot_scopes<'a>(
  directives: &mut Directives<'a>,
  context_node: *mut JSXChild<'a>,
  parent_node: &'a JSXChild<'a>,
  context: &'a TransformContext<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  unsafe {
    let node = &mut *context_node;
    let JSXChild::Element(node) = node else {
      return None;
    };
    let is_component = directives.is_component;
    if is_component || directives.is_template {
      // We are only checking non-empty v-slot here
      // since we only care about slots that introduce scope variables.
      if let Some(v_slot) = directives.v_slot.as_ref() {
        let mut identifiers = vec![];
        if let Some(JSXAttributeValue::ExpressionContainer(slot_props)) = v_slot.value.as_ref()
          && let Some(expression) = slot_props.expression.as_expression()
        {
          identifiers = context.add_identifiers(&Some(expression));
        }
        if is_component {
          context.options.slot_scopes.borrow_mut().insert(
            node.span,
            SlotScope {
              dynamic: false,
              forwarded: false,
              identifiers: identifiers.clone(),
            },
          );
        } else if let Some(parent) = context
          .options
          .slot_scopes
          .borrow_mut()
          .get_mut(&parent_node.span())
        {
          parent.identifiers = identifiers.clone();
        }
        return Some(Box::new(move || {
          context.options.remove_identifiers(identifiers);
        }));
      } else if is_component {
        context.options.slot_scopes.borrow_mut().insert(
          node.span,
          SlotScope {
            dynamic: false,
            forwarded: false,
            identifiers: vec![],
          },
        );
      }
    }
    None
  }
}

pub fn build_slots<'a>(
  directives: &'a mut Directives<'a>,
  node: &'a mut JSXElement<'a>,
  context: &'a TransformContext<'a>,
) -> (Expression<'a>, bool) {
  let ast = context.ast;
  let _node = node as *mut JSXElement;
  let tag_name = directives.tag_name;
  let is_fragment = tag_name == "Fragment" || tag_name == "_Fragment";
  let is_for_component = tag_name == "For";
  let mut slots_properties = ArenaVec::new_in(ast);
  let mut dynamic_slots = ArenaVec::new_in(ast);

  // This can be further optimized to make
  // it dynamic when the slot children use the scope variables.
  let mut has_dynamic_slots = if !context.options.optimize {
    true
  } else {
    context
      .options
      .slot_scopes
      .borrow()
      .get(&node.span)
      .is_some_and(|n| n.dynamic)
  };

  // 1. Check for slot with slotProps on component itself.
  //    <Comp v-slot="{ prop }"/>
  let mut on_component_slot_span = None;
  let mut on_component_slot_value_span = None;
  if let Some(mut dir) = directives
    .v_slot
    .as_mut()
    .map(|node| resolve_directive(node, ast))
  {
    on_component_slot_span = Some(dir.span);
    on_component_slot_value_span = dir.exp.map(|exp| exp.span());
    let is_static = dir.is_static;
    let slot_key = match dir.arg.take() {
      // `<Comp v-slot="{ prop }">` — an unnamed slot
      None => PropertyKey::new_static_identifier(SPAN, "default", ast),
      // `v-slot:foo` / `v-slot:'foo-bar'` — a static name
      Some(Expression::StringLiteral(literal)) if is_static => {
        if literal.value.as_str().is_some_and(is_simple_identifier) {
          PropertyKey::new_static_identifier(SPAN, literal.value.as_str().unwrap_or_default(), ast)
        } else {
          PropertyKey::StaticStringLiteral(literal)
        }
      }
      // `v-slot:[foo]` — evaluated, so it stays a computed key
      Some(slot_name) => {
        has_dynamic_slots = true;
        slot_name.into()
      }
    };
    slots_properties.push(ObjectPropertyKind::new_object_property(
      SPAN,
      slot_key,
      Expression::new_null_literal(SPAN, ast),
      false,
      ast,
    ))
  }

  // 2. Iterate through children and check for template slots
  //    <template v-slot:foo="{ prop }">
  let mut has_template_slots = false;
  let mut has_named_default_slot = false;
  let mut implicit_default_children = ArenaVec::new_in(ast);
  let mut seen_slot_names = HashSet::default();
  let mut conditional_branch_index = 0;

  for (i, slot_element) in node.children.iter_mut().enumerate() {
    let mut slot_dir = None;

    let _slot_element = slot_element as *mut JSXChild;
    let JSXChild::Element(slot_element) = slot_element else {
      implicit_default_children.push(unsafe { &mut *_slot_element }.take_in(&context.allocator));
      continue;
    };
    let slot_element_ptr = slot_element as *mut oxc_allocator::Box<JSXElement>;
    let mut slot_directives = Directives::new(unsafe { &mut *slot_element_ptr }, context.options);
    if if slot_directives.is_template {
      slot_dir = slot_directives
        .v_slot
        .map(|node| resolve_directive(node, ast));
      slot_dir.is_none()
    } else {
      true
    } {
      // not a <template v-slot>, skip.
      implicit_default_children.push(unsafe { &mut *_slot_element }.take_in(&context.allocator));
      continue;
    }

    if let Some(on_component_slot_span) = on_component_slot_span {
      // already has on-component slot - this is incorrect usage.
      context.options.on_error.as_ref()(
        ErrorCodes::VSlotMixedSlotUsage.message(),
        on_component_slot_span,
      );
      break;
    }

    has_template_slots = true;
    // check if name is dynamic.
    let mut static_slot_name = None;
    let slot_dir = slot_dir.unwrap();
    let slot_name = if let Some(slot_name) = slot_dir.arg {
      if let Expression::StringLiteral(name) = &slot_name {
        static_slot_name = Some(name.value.as_str().unwrap_or_default());
      } else {
        has_dynamic_slots = true;
      }
      slot_name
    } else {
      static_slot_name = Some("default");
      Expression::new_string_literal(SPAN, "default", None, ast)
    };
    let slot_props = if let Some(expression) = &slot_dir.exp {
      let span = expression.span();
      Some(FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(span, span.source_text(context.source_text), ast),
        ast,
      ))
    } else {
      None
    };
    let dir_loc = slot_dir.span;

    let slot_function = Expression::new_arrow_function_expression(
      SPAN,
      false,
      None,
      FormalParameters::boxed(
        SPAN,
        FormalParameterKind::ArrowFormalParameters,
        if let Some(slot_props) = slot_props {
          ArenaVec::from_value_in(slot_props, ast)
        } else {
          ArenaVec::new_in(ast)
        },
        None,
        ast,
      ),
      None,
      (gen_cache_node_list(&mut slot_element.children, context)).into(),
      ast,
    );

    // check if this slot is conditional (v-if/v-for)
    if let Some(condition) = slot_directives
      .v_if
      .as_mut()
      .and_then(|v_if| v_if.value.as_mut())
      .and_then(|value| context.jsx_attribute_value_to_expression(value))
    {
      has_dynamic_slots = true;
      dynamic_slots.push(
        Expression::new_conditional_expression(
          SPAN,
          condition,
          build_dynamic_slot(
            slot_name,
            slot_function,
            Some(conditional_branch_index),
            context,
          ),
          Expression::new_identifier(SPAN, "undefined", ast),
          ast,
        )
        .into(),
      );
    } else if let Some(v_else) = slot_directives
      .v_else
      .as_mut()
      .or(slot_directives.v_else_if.as_mut())
    {
      // find adjacent v-if
      let prev = if i > 0 {
        unsafe { &mut *_node }.children.get_mut(i - 1)
      } else {
        None
      };
      if let Some(JSXChild::Element(prev)) = prev
        && {
          let prev_directives = Directives::new(prev, context.options);
          prev_directives.is_template
            && (prev_directives.v_if.is_some() || prev_directives.v_else_if.is_some())
        }
        && let Some(ArrayExpressionElement::ConditionalExpression(conditional)) =
          dynamic_slots.last_mut()
      {
        let ret = get_parent_condition(&mut conditional.alternate)
          .unwrap_or(conditional as *mut oxc_allocator::Box<ConditionalExpression>);
        conditional_branch_index += 1;
        unsafe { &mut *ret }.alternate = if let Some(value) = &mut v_else.value
          && let Some(condition) = context.jsx_attribute_value_to_expression(value)
        {
          Expression::new_conditional_expression(
            SPAN,
            condition,
            build_dynamic_slot(
              slot_name,
              slot_function,
              Some(conditional_branch_index),
              context,
            ),
            Expression::new_identifier(SPAN, "undefined", ast),
            ast,
          )
        } else {
          build_dynamic_slot(
            slot_name,
            slot_function,
            Some(conditional_branch_index),
            context,
          )
        };
      } else {
        context.options.on_error.as_ref()(ErrorCodes::VElseNoAdjacentIf.message(), v_else.span);
      }
    } else if let Some(v_for) = slot_directives.v_for.as_mut() {
      has_dynamic_slots = true;
      if let Some(ForNode {
        source,
        value,
        key,
        index,
        identifiers,
      }) = get_for_parse_result(v_for, context)
      {
        context.options.remove_identifiers(identifiers);
        // Render the dynamic slots as an array and add it to the createSlot()
        // args. The runtime knows how to handle it appropriately.
        dynamic_slots.push(
          Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(context.options.helper("_renderList"), ast),
              ast,
            ),
            None,
            ArenaVec::from_array_in(
              [
                source.unwrap().into(),
                Expression::new_arrow_function_expression(
                  SPAN,
                  false,
                  None,
                  create_for_loop_params(value, key, index, None, context),
                  None,
                  (build_dynamic_slot(slot_name, slot_function, None, context)).into(),
                  ast,
                )
                .into(),
              ],
              ast,
            ),
            false,
            ast,
          )
          .into(),
        );
      };
    } else {
      // check duplicate static names
      if let Some(static_slot_name) = static_slot_name {
        if seen_slot_names.contains(static_slot_name) {
          context.options.on_error.as_ref()(ErrorCodes::VSlotDuplicateSlotNames.message(), dir_loc);
          continue;
        }
        seen_slot_names.insert(static_slot_name);
        if static_slot_name == "default" {
          has_named_default_slot = true;
        }
      }

      slots_properties.push(ObjectPropertyKind::new_object_property(
        SPAN,
        match (static_slot_name, slot_name) {
          // `v-slot:foo` — a plain identifier name
          (Some(name), _) if is_simple_identifier(name) => {
            PropertyKey::new_static_identifier(SPAN, name, ast)
          }
          // `v-slot:foo-bar` — static, but has to be quoted
          (Some(_), Expression::StringLiteral(literal)) => {
            PropertyKey::StaticStringLiteral(literal)
          }
          // `v-slot:[foo]` — evaluated
          (_, slot_name) => slot_name.into(),
        },
        Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            if is_for_component {
              ""
            } else {
              context.options.helper("_withCtx")
            },
            ast,
          ),
          None,
          ArenaVec::from_value_in(slot_function.into(), ast),
          false,
          ast,
        ),
        false,
        ast,
      ))
    }
  }

  if on_component_slot_span.is_some() {
    if let Some(ObjectPropertyKind::ObjectProperty(prop)) = slots_properties.first_mut() {
      prop.value = Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          if is_for_component {
            ""
          } else {
            context.options.helper("_withCtx")
          },
          ast,
        ),
        None,
        ArenaVec::from_value_in(
          Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
              SPAN,
              FormalParameterKind::ArrowFormalParameters,
              if let Some(span) = on_component_slot_value_span {
                {
                  ArenaVec::from_value_in(
                    FormalParameter::new_plain(
                      SPAN,
                      BindingPattern::new_binding_identifier(
                        span,
                        span.source_text(context.source_text),
                        ast,
                      ),
                      ast,
                    ),
                    ast,
                  )
                }
              } else {
                ArenaVec::new_in(ast)
              },
              None,
              ast,
            ),
            None,
            (gen_cache_node_list(&mut implicit_default_children, context)).into(),
            ast,
          )
          .into(),
          ast,
        ),
        false,
        ast,
      )
    }
  } else if !has_template_slots {
    // implicit default slot (on component)
    slots_properties.push(ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, "default", ast),
      Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(
            if is_fragment || is_for_component {
              ""
            } else {
              context.options.helper("_withCtx")
            },
            ast,
          ),
          ast,
        ),
        None,
        ArenaVec::from_value_in(
          gen_getter(
            gen_cache_node_list(&mut implicit_default_children, context),
            ast,
          )
          .into(),
          ast,
        ),
        false,
        ast,
      ),
      false,
      ast,
    ));
  } else if !implicit_default_children.is_empty() {
    // implicit default slot (mixed with named slots)
    if has_named_default_slot {
      context.options.on_error.as_ref()(
        ErrorCodes::VSlotExtraneousDefaultSlotChildren.message(),
        implicit_default_children[0].span(),
      )
    } else {
      slots_properties.push(ObjectPropertyKind::new_object_property(
        SPAN,
        PropertyKey::new_static_identifier(SPAN, "default", ast),
        Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            if is_for_component {
              ""
            } else {
              context.options.helper("_withCtx")
            },
            ast,
          ),
          None,
          ArenaVec::from_value_in(
            gen_getter(
              gen_cache_node_list(&mut implicit_default_children, context),
              ast,
            )
            .into(),
            ast,
          ),
          false,
          ast,
        ),
        false,
        ast,
      ));
    }
  }

  if is_dynamic_slots_component(tag_name) {
    has_dynamic_slots = true;
  }
  let slot_flag = if has_dynamic_slots {
    SlotFlags::DYNAMIC
  } else if let Some(slot_static) = context.options.slot_scopes.borrow().get(&node.span)
    && slot_static.forwarded
  {
    SlotFlags::FORWARDED
  } else {
    SlotFlags::STABLE
  };
  slots_properties.push(ObjectPropertyKind::new_object_property(
    SPAN,
    PropertyKey::new_static_identifier(SPAN, "_", ast),
    // 2 = compiled but dynamic = can skip normalization, but must run diff
    // 1 = compiled and static = can skip normalization AND diff as optimized
    Expression::new_numeric_literal(SPAN, slot_flag as i32 as f64, None, ast),
    false,
    ast,
  ));
  // covert Fragment's object slots to array
  let mut slots = if is_fragment {
    has_dynamic_slots = false;
    slots_properties
      .into_iter()
      .find_map(|prop| {
        if let ObjectPropertyKind::ObjectProperty(mut prop) = prop
          && let PropertyKey::StaticIdentifier(key) = &prop.key
          && key.name == "default"
          && let Expression::CallExpression(exp) = &mut prop.value
          && let Some(Argument::ArrowFunctionExpression(value)) = exp.arguments.first_mut()
          && let Some(expr) = match &mut value.body {
            ArrowFunctionBody::FunctionBody(body) => match body.statements.get_mut(0) {
              Some(Statement::ExpressionStatement(stmt)) => {
                Some(stmt.expression.take_in(&context.allocator))
              }
              _ => None,
            },
            body => body
              .as_expression_mut()
              .map(|expression| expression.take_in(&context.allocator)),
          }
        {
          Some(expr)
        } else {
          None
        }
      })
      .unwrap()
  } else {
    Expression::new_object_expression(SPAN, slots_properties, ast)
  };
  if !dynamic_slots.is_empty() {
    slots = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_createSlots"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          slots.into(),
          Expression::new_array_expression(SPAN, dynamic_slots, ast).into(),
        ],
        ast,
      ),
      false,
      ast,
    )
  }

  (slots, has_dynamic_slots)
}

fn build_dynamic_slot<'a>(
  name: Expression<'a>,
  _fn: Expression<'a>,
  index: Option<i32>,
  context: &TransformContext<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  let mut props = ArenaVec::from_array_in(
    [
      ObjectPropertyKind::new_object_property(
        SPAN,
        PropertyKey::new_static_identifier(SPAN, "name", ast),
        name,
        false,
        ast,
      ),
      ObjectPropertyKind::new_object_property(
        SPAN,
        PropertyKey::new_static_identifier(SPAN, "fn", ast),
        _fn,
        false,
        ast,
      ),
    ],
    ast,
  );
  if let Some(index) = index {
    props.push(ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, "key", ast),
      Expression::new_string_literal(SPAN, Str::from_str_in(&index.to_string(), ast), None, ast),
      false,
      ast,
    ))
  }
  Expression::new_object_expression(SPAN, props, ast)
}

/// Generates the children list of a slot function.
///
/// The list handed to `cache_static_children` is the very array this returns,
/// so stringification may splice it. That is what makes slot content safe to
/// stringify here: the nodes removed from the list are removed from the array
/// the slot function actually returns.
fn gen_cache_node_list<'a>(
  node_children: &mut oxc_allocator::Vec<'a, JSXChild<'a>>,
  context: &'a TransformContext<'a>,
) -> Expression<'a> {
  context.gen_node_list(
    {
      let mut children = VNodeCallChildren::B(node_children);
      cache_static_children(
        Some(Either::B(&mut children)),
        node_children,
        context,
        &mut context.codegen_map.borrow_mut(),
        NsContext::default(),
      );
      children
    },
    &mut context.codegen_map.borrow_mut(),
  )
}
