use napi::bindgen_prelude::Either3;
use oxc_allocator::{ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::{
  Expression, FormalParameterKind, FormalParameters, JSXAttributeItem, JSXAttributeName,
  JSXAttributeValue, JSXChild, JSXClosingElement, JSXElement, JSXElementName, JSXOpeningElement,
  ObjectPropertyKind, PropertyKey, Str,
};

use oxc_semantic::ScopeFlags;
use oxc_span::{GetSpan, SPAN, Span};

use crate::{
  ast::NodeTypes,
  transform::{TransformContext, utils::is_dynamic_slots_component},
};
use common::{
  check::is_slots_expression, directive::Directives, error::ErrorCodes, options::SlotScope,
  patch_flag::PatchFlags, text::is_empty_text,
};

/// # SAFETY
pub unsafe fn transform_v_slots<'a>(
  directives: &mut Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let JSXChild::Element(node) = (unsafe { &mut *context_node }) else {
    return None;
  };

  let ast = context.ast;
  let node_span = node.span;
  let node_ptr = node as *mut oxc_allocator::Box<JSXElement>;
  let is_component = directives.is_component;
  if is_component && directives.v_slots.is_none() {
    let mut first_child_index = None;
    for (i, child) in unsafe { &mut *node_ptr }.children.iter().enumerate() {
      if !is_empty_text(child) {
        if first_child_index.is_some() {
          first_child_index = None;
          break;
        }
        first_child_index = Some(i);
      }
    }
    if let Some(first_child_index) = first_child_index
      && let Some(child) = unsafe { &mut *node_ptr }
        .children
        .get_mut(first_child_index)
      && let JSXChild::ExpressionContainer(exp) = child
      && let Some(exp) = exp.expression.as_expression_mut()
      && let Some(maybe_slots) = is_slots_expression(exp)
    {
      unsafe { &mut *node_ptr }
        .opening_element
        .attributes
        .push(JSXAttributeItem::new_attribute(
          SPAN,
          JSXAttributeName::new_identifier(SPAN, "v-slots", ast),
          Some(JSXAttributeValue::new_expression_container(
            SPAN,
            if maybe_slots {
              Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(
                  SPAN,
                  Str::from_str_in(context.options.helper("_normalizeSlots"), ast),
                  ast,
                ),
                None,
                ArenaVec::from_value_in(exp.take_in(&ast.allocator()).into(), ast),
                false,
                ast,
              )
            } else {
              exp.take_in(&ast.allocator())
            }
            .into(),
            ast,
          )),
          ast,
        ));
      if let JSXAttributeItem::Attribute(attribute) =
        node.opening_element.attributes.last_mut().unwrap()
      {
        directives.v_slots = Some(attribute);
      }
      unsafe { &mut *node_ptr }.children.remove(first_child_index);
    }
  }

  if let Some(dir) = directives.v_slots.as_mut() {
    if !is_component {
      context.options.on_error.as_ref()(ErrorCodes::VSlotMisplaced.message(), node_span);
      return None;
    }

    if let Some(JSXAttributeValue::ExpressionContainer(value)) = &mut dir.value
      && let Some(expression) = value.expression.as_expression_mut()
    {
      if expression.is_function() {
        *expression = Expression::new_object_expression(
          SPAN,
          ArenaVec::from_value_in(
            ObjectPropertyKind::new_object_property(
              SPAN,
              PropertyKey::new_static_identifier(SPAN, "default", ast),
              expression.take_in(&context.allocator),
              false,
              ast,
            ),
            ast,
          ),
          ast,
        )
      }

      proccess_default_children(node_ptr, expression, context);

      let mut has_dynamic_slots = true;
      let is_for_component = directives.tag_name == "For";
      if let Expression::ObjectExpression(obj) = expression
        && context.options.optimize
      {
        let semantic = context.options.semantic.as_ptr();
        if !is_dynamic_slots_component(directives.tag_name)
          && !obj.properties.iter().any(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) => p.key.is_computed() || !p.value.is_function(),
            _ => true,
          })
        {
          has_dynamic_slots = false;
          for prop in obj.properties.iter_mut() {
            if let ObjectPropertyKind::ObjectProperty(prop) = prop
              && let Some((scope_id, span)) = match &prop.value {
                Expression::FunctionExpression(f) => Some((f.scope_id(), f.span)),
                Expression::ArrowFunctionExpression(f) => Some((f.scope_id(), f.span)),
                _ => None,
              }
            {
              let identifiers = unsafe { &*semantic }
                .scoping()
                .get_bindings(scope_id)
                .keys()
                .map(|id| id.as_str())
                .collect::<Vec<_>>();
              context.options.slot_scopes.borrow_mut().insert(
                span,
                SlotScope {
                  dynamic: false,
                  forwarded: false,
                  identifiers,
                },
              );
              prop.value = context.process_expression(&mut prop.value).0;
            }
          }
        }
      }
      let mut exp = if has_dynamic_slots {
        context.process_expression(expression).0
      } else {
        expression.take_in(&context.allocator)
      };
      Some(Box::new(move || {
        if let Some(NodeTypes::VNodeCall(vnode_call)) =
          context.codegen_map.borrow_mut().get_mut(&node_span)
        {
          let mut patch_flag = vnode_call.patch_flag.unwrap_or_default();
          if let Expression::ObjectExpression(obj) = &mut exp
            && !has_dynamic_slots
          {
            has_dynamic_slots = obj.properties.iter().any(|prop| {
              if let ObjectPropertyKind::ObjectProperty(prop) = prop
                && prop.value.is_function()
              {
                context
                  .options
                  .slot_scopes
                  .borrow_mut()
                  .shift_remove(&prop.value.span())
                  .is_some_and(|n| n.dynamic)
              } else {
                false
              }
            });
            if !has_dynamic_slots {
              if !is_for_component {
                for prop in obj.properties.iter_mut() {
                  if let ObjectPropertyKind::ObjectProperty(prop) = prop {
                    prop.value = Expression::new_call_expression(
                      SPAN,
                      Expression::new_identifier(
                        SPAN,
                        Str::from_str_in(context.options.helper("_normalizeSlot"), ast),
                        ast,
                      ),
                      None,
                      ArenaVec::from_value_in(prop.value.take_in(&context.allocator).into(), ast),
                      false,
                      ast,
                    )
                  }
                }
              }
              obj.properties.insert(
                0,
                ObjectPropertyKind::new_object_property(
                  SPAN,
                  PropertyKey::new_static_identifier(SPAN, "_", ast),
                  Expression::new_numeric_literal(SPAN, 1_f64, None, ast),
                  false,
                  ast,
                ),
              );
            }
          }
          if has_dynamic_slots {
            if is_for_component {
              exp = Expression::new_object_expression(
                SPAN,
                ArenaVec::from_array_in(
                  [
                    ObjectPropertyKind::new_spread_property(SPAN, exp, ast),
                    ObjectPropertyKind::new_object_property(
                      SPAN,
                      PropertyKey::new_static_identifier(SPAN, "_", ast),
                      Expression::new_numeric_literal(SPAN, 2_f64, None, ast),
                      false,
                      ast,
                    ),
                  ],
                  ast,
                ),
                ast,
              );
            }
            patch_flag |= PatchFlags::DynamicSlots as i32;
            vnode_call.patch_flag = Some(patch_flag);
          }
          vnode_call.children = Some(Either3::C(exp));
        }
      }))
    } else {
      context.options.on_error.as_ref()(ErrorCodes::VSlotsNoExpression.message(), dir.span);
      None
    }
  } else {
    None
  }
}

fn proccess_default_children<'a>(
  node_ptr: *mut oxc_allocator::Box<JSXElement<'a>>,
  expression: &mut Expression<'a>,
  context: &'a TransformContext,
) {
  let ast = context.ast;
  let node = unsafe { &*node_ptr };
  let semantic_ptr = context.options.semantic.as_ptr();
  if node.children.iter().any(|c| !is_empty_text(c)) {
    let (scope_id, node_id) = {
      let node = unsafe { &*semantic_ptr }.nodes().get_node(node.node_id());
      (node.scope_id(), node.id())
    };

    let scope_id = unsafe { &mut *semantic_ptr }.scoping_mut().add_scope(
      Some(scope_id),
      node_id,
      ScopeFlags::Arrow | ScopeFlags::Function,
    );
    let default_slot = ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, "default", ast),
      Expression::new_arrow_function_expression_with_scope_id_and_pure_and_pife(
        SPAN,
        false,
        None,
        FormalParameters::boxed(
          SPAN,
          FormalParameterKind::ArrowFormalParameters,
          ArenaVec::new_in(ast),
          None,
          ast,
        ),
        None,
        Expression::new_jsx_element(
          Span::new(0, 0),
          JSXOpeningElement::boxed(
            SPAN,
            JSXElementName::new_identifier(SPAN, "", ast),
            None,
            ArenaVec::new_in(ast),
            ast,
          ),
          unsafe { &mut *node_ptr }
            .children
            .take_in(&context.allocator),
          Some(JSXClosingElement::boxed(
            SPAN,
            JSXElementName::new_identifier(SPAN, "", ast),
            ast,
          )),
          ast,
        )
        .into(),
        scope_id,
        false,
        false,
        ast,
      ),
      false,
      ast,
    );
    match expression {
      Expression::ObjectExpression(obj) => {
        obj.properties.insert(0, default_slot);
      }
      Expression::Identifier(_) => {
        *expression = Expression::new_object_expression(
          SPAN,
          ArenaVec::from_array_in(
            [
              default_slot,
              ObjectPropertyKind::new_spread_property(
                SPAN,
                expression.take_in(&ast.allocator()),
                ast,
              ),
            ],
            ast,
          ),
          ast,
        );
      }
      _ => {}
    }
  }
}
