use oxc_allocator::{ArenaBox, ArenaVec, TakeIn};
use oxc_ast::ast::{
  Argument, CallExpression, Expression, ObjectProperty, ObjectPropertyKind, PropertyKey, Str,
};

use oxc_span::SPAN;

use crate::{ast::NodeTypes, transform::TransformContext};

fn get_unnormalized_props<'a>(
  props: &mut Expression<'a>,
  call_path: &mut Vec<&mut Expression<'a>>,
) -> *mut Expression<'a> {
  let _props = props as *mut _;
  if let Expression::CallExpression(props) = props
    && ["_normalizeProps", "_guardReactiveProps"].contains(&props.callee_name().unwrap_or_default())
  {
    call_path.push(unsafe { &mut *_props });
    return get_unnormalized_props(
      props.arguments.get_mut(0).unwrap().to_expression_mut(),
      call_path,
    );
  }
  props
}

pub fn inject_prop<'a>(
  node: &mut NodeTypes<'a>,
  prop: ObjectProperty<'a>,
  context: &TransformContext<'a>,
) -> Option<ObjectProperty<'a>> {
  let ast = context.ast;
  let NodeTypes::VNodeCall(node) = node else {
    if let NodeTypes::CacheExpression(expression) = node
      && let Expression::CallExpression(expression) = expression
      && expression.callee.is_specific_id("_renderSlot")
    {
      for i in [2, 3, 4] {
        if expression.arguments.get(i).is_none() {
          expression.arguments.push(if i == 2 {
            Expression::new_object_expression(SPAN, ArenaVec::new_in(ast), ast).into()
          } else {
            Expression::new_identifier(SPAN, "undefined", ast).into()
          })
        }
      }
      expression.arguments.push(prop.value.into());
      return None;
    }
    return Some(prop);
  };
  let mut props_with_injection = None;
  // 1. mergeProps(...)
  // 2. toHandlers(...)
  // 3. normalizeProps(...)
  // 4. normalizeProps(guardReactiveProps(...))
  //
  // we need to get the real props before normalization
  let mut call_path = vec![];
  let mut parent_call = None;
  if let Some(mut props) = node.props.as_mut() {
    if let Expression::CallExpression(_) = props {
      props = unsafe { &mut *get_unnormalized_props(props, &mut call_path) };
      parent_call = call_path.last_mut();
    }
    if let Expression::CallExpression(props) = props {
      // merged props... add ours
      // only inject key to object literal if it's the first argument so that
      // if doesn't override user provided keys
      let callee_name = unsafe { &*(props as *mut oxc_allocator::Box<CallExpression>) }
        .callee_name()
        .unwrap_or_default();
      let first = props.arguments.first_mut();
      if let Some(first) = first
        && let Argument::ObjectExpression(first) = first
      {
        if callee_name.eq("_toHandlers") {
          // #2366
          props_with_injection = Some(Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(
                if context.options.merge_props {
                  context.options.helper("_mergeProps")
                } else {
                  "Object.assign"
                },
                ast,
              ),
              ast,
            ),
            None,
            ArenaVec::from_array_in(
              [
                Expression::new_object_expression(
                  SPAN,
                  ArenaVec::from_value_in(
                    ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(prop, ast)),
                    ast,
                  ),
                  ast,
                )
                .into(),
                Expression::CallExpression(props.take_in_box(&context.allocator)).into(),
              ],
              ast,
            ),
            false,
            ast,
          ));
        } else {
          // #6631
          if !first.properties.iter().any(|p| {
            p.as_property()
              .map(|p| {
                if let PropertyKey::StaticIdentifier(key) = &p.key
                  && let PropertyKey::StaticIdentifier(prop_key) = &prop.key
                {
                  key.name == prop_key.name
                } else {
                  false
                }
              })
              .unwrap_or_default()
          }) {
            first.properties.insert(
              0,
              ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(prop, ast)),
            );
          }
        }
      } else {
        props.arguments.insert(
          0,
          Expression::new_object_expression(
            SPAN,
            ArenaVec::from_value_in(
              ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(prop, ast)),
              ast,
            ),
            ast,
          )
          .into(),
        )
      }
      if props_with_injection.is_none() {
        props_with_injection = Some(Expression::CallExpression(
          props.take_in_box(&context.allocator),
        ));
      }
    } else if let Expression::ObjectExpression(props) = props {
      if !props.properties.iter().any(|p| {
        p.as_property()
          .map(|p| {
            if let PropertyKey::StaticIdentifier(key) = &p.key
              && let PropertyKey::StaticIdentifier(prop_key) = &prop.key
            {
              key.name == prop_key.name
            } else {
              false
            }
          })
          .unwrap_or_default()
      }) {
        props.properties.insert(
          0,
          ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(prop, ast)),
        );
      }
      props_with_injection = Some(Expression::ObjectExpression(
        props.take_in_box(&context.allocator),
      ));
    } else {
      // single v-bind with expression, return a merged replacement
      props_with_injection = Some(Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(
            if context.options.merge_props {
              context.options.helper("_mergeProps")
            } else {
              "Object.assign"
            },
            ast,
          ),
          ast,
        ),
        None,
        ArenaVec::from_array_in(
          [
            Expression::new_object_expression(
              SPAN,
              ArenaVec::from_value_in(
                ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(prop, ast)),
                ast,
              ),
              ast,
            )
            .into(),
            props.take_in(&context.allocator).into(),
          ],
          ast,
        ),
        false,
        ast,
      ));
      // in the case of nested helper call, e.g. `normalizeProps(guardReactiveProps(props))`,
      // it will be rewritten as `normalizeProps(mergeProps({ key: 0 }, props))`,
      // the `guardReactiveProps` will no longer be needed
      if let Some(Expression::CallExpression(parent)) = parent_call
        && parent
          .callee_name()
          .unwrap_or_default()
          .eq("_guardReactiveProps")
      {
        let len = call_path.len();
        call_path.remove(len - 1);
        parent_call = None;
      }
    }
  } else {
    props_with_injection = Some(Expression::new_object_expression(
      SPAN,
      ArenaVec::from_value_in(
        ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(prop, ast)),
        ast,
      ),
      ast,
    ));
  };

  if let Some(Expression::CallExpression(parent_call)) = parent_call {
    parent_call
      .arguments
      .insert(0, props_with_injection.unwrap().into());
  } else {
    node.props = props_with_injection;
  }
  None
}

pub fn is_dynamic_slots_component(tag_name: &str) -> bool {
  tag_name.ends_with("Provider") || tag_name.ends_with("Isolator")
}
