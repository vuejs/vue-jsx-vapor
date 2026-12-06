use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
  BinaryOperator, BindingPattern, Expression, FormalParameterKind, FormalParameters,
  IdentifierName, MemberExpression, ObjectPropertyKind, PropertyKey, Statement, Str,
  VariableDeclaration, VariableDeclarationKind, VariableDeclarator,
};
use std::borrow::Cow;
use std::mem;

use common::check::is_constant_node;
use common::directive::Modifiers;
use common::directive::get_modifier_prop_name;
use common::expression::gen_getter;
use common::patch_flag::VaporSingleRoot;
use common::text::capitalize;
use indexmap::IndexMap;
use napi::bindgen_prelude::Either3;

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::directive::gen_directive_modifiers;
use crate::generate::event::gen_event_handler;
use crate::generate::expression::gen_expression;
use crate::generate::expression::gen_identifier;
use crate::generate::prop::gen_prop_key;
use crate::generate::prop::gen_prop_value;
use crate::generate::prop::get_handler_modifier_postfix;
use crate::generate::slot::gen_raw_slots;
use crate::generate::v_model::gen_model_handler;
use crate::ir::component::IRProp;
use crate::ir::component::IRProps;
use crate::ir::component::IRPropsStatic;
use crate::ir::index::BlockIRNode;
use crate::ir::index::CreateComponentIRNode;
use common::text::to_valid_asset_id;

pub fn gen_create_component<'a>(
  statements: &mut oxc_allocator::Vec<'a, Statement<'a>>,
  operation: CreateComponentIRNode<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) {
  let ast = context.ast;
  let CreateComponentIRNode {
    tag,
    tag_span,
    root,
    props,
    slots,
    once,
    id,
    asset,
    use_create_element,
    ns,
    ..
  } = operation;

  let tag = if use_create_element {
    Expression::new_string_literal(SPAN, Str::from_str_in(tag, ast), None, ast).into()
  } else if asset {
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(&to_valid_asset_id(tag, "component"), ast),
      ast,
    )
    .into()
  } else if let Some((ns, rest)) = tag.split_once('.') {
    let mut expression = gen_identifier(ns, context, tag_span, None);
    for part in rest.split('.') {
      expression = MemberExpression::new_static_member_expression(
        SPAN,
        expression,
        IdentifierName::new(SPAN, part, ast),
        false,
        ast,
      )
      .into();
    }
    expression.into()
  } else {
    gen_expression(
      Expression::new_identifier(tag_span, Str::from_str_in(tag, ast), ast),
      context,
      None,
      false,
    )
    .into()
  };

  let raw_props = gen_raw_props(props, context);
  let _context_block = context_block as *mut BlockIRNode;
  let mut slot_declarations = Vec::new();
  let raw_slots = gen_raw_slots(
    slots,
    context,
    unsafe { &mut *_context_block },
    &mut slot_declarations,
  );

  let mut arguments = ArenaVec::from_value_in(tag, ast);
  if let Some(raw_props) = raw_props {
    arguments.push(raw_props.into());
  } else if root != 0 || once || raw_slots.is_some() {
    arguments.push(Expression::new_null_literal(SPAN, ast).into());
  }
  if let Some(raw_slots) = raw_slots {
    arguments.push(raw_slots.into());
  } else if root != 0 || once {
    arguments.push(Expression::new_null_literal(SPAN, ast).into());
  }
  if root == 1 {
    arguments.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  } else if root == VaporSingleRoot::SLOT as i32 {
    // the single root of a slot body (`VaporSingleRoot.SLOT`)
    arguments.push(Expression::new_numeric_literal(SPAN, root as f64, None, ast).into());
  } else if once {
    arguments.push(Expression::new_null_literal(SPAN, ast).into())
  }
  if once {
    arguments.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  }
  // The component/plain-element helpers may fall back to a plain element at
  // runtime, which needs the surrounding namespace (1 = SVG, 2 = MathML).
  // HTML (0) is the default, so it is omitted to keep output minimal.
  if ns != 0 {
    while arguments.len() < 5 {
      arguments.push(Expression::new_null_literal(SPAN, ast).into());
    }
    arguments.push(Expression::new_numeric_literal(SPAN, ns as f64, None, ast).into());
  }
  if !slot_declarations.is_empty() {
    statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
      SPAN,
      VariableDeclarationKind::Let,
      ArenaVec::from_iter_in(
        slot_declarations.iter().map(|name| {
          VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(name, ast), ast),
            None,
            None,
            false,
            ast,
          )
        }),
        ast,
      ),
      false,
      ast,
    )));
  }
  statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
    SPAN,
    VariableDeclarationKind::Const,
    ArenaVec::from_value_in(
      VariableDeclarator::new(
        SPAN,
        BindingPattern::new_binding_identifier(
          SPAN,
          Str::from_str_in(&format!("_n{id}"), ast),
          ast,
        ),
        None,
        Some(Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(
              context.options.helper(if use_create_element {
                "_createPlainElement"
              } else {
                "_createComponent"
              }),
              ast,
            ),
            ast,
          ),
          None,
          arguments,
          false,
          ast,
        )),
        false,
        ast,
      ),
      ast,
    ),
    false,
    ast,
  )));
}

pub fn gen_raw_props<'a>(
  mut props: Vec<IRProps<'a>>,
  context: &'a CodegenContext<'a>,
) -> Option<Expression<'a>> {
  let props_len = props.len();
  if let Either3::A(static_props) = &props[0] {
    if static_props.is_empty() && props_len == 1 {
      return None;
    }
    let static_props = props.remove(0);
    if let Either3::A(static_props) = static_props {
      Some(gen_static_props(
        static_props,
        context,
        gen_dynamic_props(props, context),
      ))
    } else {
      None
    }
  } else if props_len > 0 {
    // all dynamic
    Some(gen_static_props(
      vec![],
      context,
      gen_dynamic_props(props, context),
    ))
  } else {
    None
  }
}

struct HandlerGroup<'a> {
  pub key_frag: PropertyKey<'a>,
  pub handlers: Vec<Expression<'a>>,
  index: usize,
}
fn add_handler<'a>(
  handler_groups: &mut IndexMap<String, HandlerGroup<'a>>,
  properties: &mut oxc_allocator::Vec<ObjectPropertyKind>,
  key_name: String,
  key_frag: PropertyKey<'a>,
  handler_exp: Expression<'a>,
) {
  if handler_groups.get_mut(&key_name).is_none() {
    let index = properties.len();
    handler_groups.insert(
      key_name.clone(),
      HandlerGroup {
        key_frag,
        index,
        handlers: vec![],
      },
    );
  }
  handler_groups
    .get_mut(&key_name)
    .unwrap()
    .handlers
    .push(handler_exp);
}

fn gen_static_props<'a>(
  props: IRPropsStatic<'a>,
  context: &'a CodegenContext<'a>,
  dynamic_props: Option<Expression<'a>>,
) -> Expression<'a> {
  let ast = context.ast;
  let mut properties = ArenaVec::new_in(ast);
  let mut handler_groups = IndexMap::new();

  for mut prop in props {
    if prop.handler {
      let Modifiers {
        keys,
        non_keys,
        options,
      } = prop.handler_modifiers.unwrap_or(Modifiers {
        keys: vec![],
        non_keys: vec![],
        options: vec![],
      });

      // group under the same key the prop is emitted with — event options
      // like `Capture` are part of the emitted name (`onClickCapture`)
      let key_name = format!(
        "\"on{}{}\"",
        capitalize(if let Expression::StringLiteral(key) = &prop.key {
          Cow::Borrowed(key.value.as_str().unwrap_or_default())
        } else {
          unreachable!()
        }),
        get_handler_modifier_postfix(&options)
      );

      let key_frag = gen_prop_key(
        prop.key,
        prop.runtime_camelize,
        prop.modifier,
        prop.handler,
        options,
        false,
        context,
      );
      let has_modifiers = !keys.is_empty() || !non_keys.is_empty();
      if has_modifiers || prop.values.len() <= 1 {
        let handler_exp = gen_event_handler(context, prop.values, &keys, &non_keys, false);
        add_handler(
          &mut handler_groups,
          &mut properties,
          key_name,
          key_frag,
          handler_exp,
        );
      } else {
        // no modifiers: flatten multiple handler values
        for value in prop.values.drain(..) {
          let handler_exp = gen_event_handler(context, vec![value], &keys, &non_keys, false);
          add_handler(
            &mut handler_groups,
            &mut properties,
            key_name.clone(),
            key_frag.clone_in(ast.allocator()),
            handler_exp,
          );
        }
      }
      continue;
    }

    // v-model on component: synthesize onUpdate:* and modifiers props, and
    // dedupe/merge with user provided @update:* handlers.
    if prop.model {
      let prop_key = prop.key.clone_in(ast.allocator());
      let prop_value = prop
        .values
        .first()
        .map(|value| value.clone_in(ast.allocator()))
        .unwrap();
      let prop_model_modifiers = prop.model_modifiers.clone();
      prop.model = false;
      gen_prop(&mut properties, prop, context, true);
      gen_model(
        Some(&mut handler_groups),
        &mut properties,
        prop_key,
        prop_value,
        prop_model_modifiers,
        context,
      );
    } else {
      // normal (non-handler) props
      gen_prop(&mut properties, prop, context, true);
    }
  }

  // fill handler placeholders
  for mut group in handler_groups.into_values() {
    let handler_value = if group.handlers.len() > 1 {
      Expression::new_array_expression(
        SPAN,
        ArenaVec::from_iter_in(group.handlers.into_iter().map(|e| e.into()), ast),
        ast,
      )
    } else {
      group.handlers.remove(0)
    };
    properties.insert(
      group.index,
      ObjectPropertyKind::new_object_property(
        SPAN,
        group.key_frag,
        gen_getter(handler_value, ast),
        false,
        ast,
      ),
    );
  }

  if let Some(dynamic_props) = dynamic_props {
    properties.push(ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, Str::new_const("$"), ast),
      dynamic_props,
      false,
      ast,
    ));
  }
  Expression::new_object_expression(SPAN, properties, ast)
}

fn gen_dynamic_props<'a>(
  props: Vec<IRProps<'a>>,
  context: &'a CodegenContext<'a>,
) -> Option<Expression<'a>> {
  let ast = context.ast;
  let mut frags = ArenaVec::new_in(ast);
  for p in props {
    let mut expr = None;
    if let Either3::A(p) = p {
      if !p.is_empty() {
        frags.push(gen_static_props(p, context, None))
      }
      continue;
    } else if let Either3::B(p) = p {
      let mut properties = ArenaVec::new_in(ast);
      gen_prop(&mut properties, p, context, false);
      expr = Some(Expression::new_object_expression(SPAN, properties, ast));
    } else if let Either3::C(p) = p {
      let expression = gen_expression(p.value, context, None, false);
      expr = if p.handler {
        Some(Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_toHandlers"), ast),
            ast,
          ),
          None,
          ArenaVec::from_value_in(expression.into(), ast),
          false,
          ast,
        ))
      } else {
        Some(expression)
      }
    }
    frags.push(Expression::new_arrow_function_expression(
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
      expr.unwrap().into(),
      ast,
    ));
  }
  if !frags.is_empty() {
    return Some(Expression::new_array_expression(
      SPAN,
      ArenaVec::from_iter_in(frags.into_iter().map(|i| i.into()), ast),
      ast,
    ));
  }
  None
}

fn gen_prop<'a>(
  properties: &mut oxc_allocator::Vec<'a, ObjectPropertyKind<'a>>,
  mut prop: IRProp<'a>,
  context: &'a CodegenContext<'a>,
  is_static: bool,
) {
  let direct_static_literal = is_direct_static_literal_prop(&prop);
  let ast = context.ast;
  let model = prop.model;
  let handler = prop.handler;
  let to_display_string = prop.to_display_string;
  let Modifiers {
    keys,
    non_keys,
    options,
  } = prop.handler_modifiers.unwrap_or(Modifiers {
    keys: vec![],
    non_keys: vec![],
    options: vec![],
  });
  let values = mem::take(&mut prop.values);

  let model_modifiers = prop.model_modifiers.take();
  let model = if model {
    let mut properties = ArenaVec::new_in(ast);
    gen_model(
      None,
      &mut properties,
      prop.key.clone_in(ast.allocator()),
      values[0].clone_in(ast.allocator()),
      model_modifiers,
      context,
    );
    Some(properties)
  } else {
    None
  };

  let value = if handler {
    gen_event_handler(
      context, values, &keys, &non_keys, true, /* wrap handlers passed to components */
    )
  } else {
    let mut values = gen_prop_value(values, context);
    if let Some(normalize) = prop.normalize {
      values = Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(
            context.options.helper(if normalize == "class" {
              "_normalizeClass"
            } else {
              "_normalizeStyle"
            }),
            ast,
          ),
          ast,
        ),
        None,
        ArenaVec::from_value_in(values.into(), ast),
        false,
        ast,
      );
    }
    if to_display_string {
      values = Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(context.options.helper("_toDisplayString"), ast),
          ast,
        ),
        None,
        ArenaVec::from_value_in(values.into(), ast),
        false,
        ast,
      );
    }
    if is_static {
      if direct_static_literal {
        values
      } else {
        gen_getter(values, ast)
      }
    } else {
      values
    }
  };

  let key = gen_prop_key(
    prop.key,
    prop.runtime_camelize,
    prop.modifier,
    handler,
    options,
    false,
    context,
  );
  let computed = key.is_expression();
  properties.push(ObjectPropertyKind::new_object_property(
    SPAN, key, value, computed, ast,
  ));

  if let Some(model) = model {
    properties.extend(model);
  }
}

// Static literal values are safe to emit directly because reading them cannot
// touch reactive state. Keep handlers, v-model values, and dynamic expressions
// as getter sources to preserve lazy access and merge semantics.
fn is_direct_static_literal_prop(prop: &IRProp) -> bool {
  matches!(prop.key, Expression::StringLiteral(_))
    && !prop.handler
    && !prop.model
    && prop.values.len() == 1
    && is_constant_node(&prop.values[0])
}

fn gen_model<'a>(
  handler_groups: Option<&mut IndexMap<String, HandlerGroup<'a>>>,
  properties: &mut oxc_allocator::Vec<ObjectPropertyKind<'a>>,
  key: Expression<'a>,
  value: Expression<'a>,
  model_modifiers: Option<Vec<String>>,
  context: &'a CodegenContext<'a>,
) {
  let ast = context.ast;

  // modelModifiers prop
  let is_static = matches!(key, Expression::StringLiteral(_));
  let modifiers = if let Some(model_modifiers) = model_modifiers
    && !model_modifiers.is_empty()
  {
    let modifers_key = if let Expression::StringLiteral(key) = &key {
      PropertyKey::new_static_identifier(
        SPAN,
        Str::from_str_in(
          &get_modifier_prop_name(key.value.as_str().unwrap_or_default()),
          ast,
        ),
        ast,
      )
    } else {
      Expression::new_binary_expression(
        SPAN,
        gen_expression(key.clone_in(ast.allocator()), context, None, false),
        BinaryOperator::Addition,
        Expression::new_string_literal(SPAN, Str::new_const("Modifiers"), None, ast),
        ast,
      )
      .into()
    };
    let modifiers_val = Expression::ObjectExpression(gen_directive_modifiers(model_modifiers, ast));

    Some(ObjectPropertyKind::new_object_property(
      SPAN,
      modifers_key,
      modifiers_val,
      !is_static,
      ast,
    ))
  } else {
    None
  };

  // onUpdate:* handler
  let handler_value = gen_model_handler(value, context);
  if let Expression::StringLiteral(key) = &key {
    let key_name = format!("\"onUpdate:{}\"", key.value.as_str().unwrap_or_default());
    let key_frag =
      PropertyKey::new_static_identifier(key.span, Str::from_str_in(&key_name, ast), ast);
    if let Some(handler_groups) = handler_groups {
      add_handler(
        handler_groups,
        properties,
        key_name,
        key_frag,
        handler_value,
      );
    } else {
      properties.push(ObjectPropertyKind::new_object_property(
        SPAN,
        key_frag,
        gen_getter(handler_value, ast),
        false,
        ast,
      ));
    }
  } else {
    properties.push(ObjectPropertyKind::new_object_property(
      SPAN,
      Expression::new_binary_expression(
        SPAN,
        Expression::new_string_literal(SPAN, Str::new_const("onUpdate:"), None, ast),
        BinaryOperator::Addition,
        gen_expression(key, context, None, false),
        ast,
      )
      .into(),
      handler_value,
      !is_static,
      ast,
    ));
  };

  if let Some(modifiers) = modifiers {
    properties.push(modifiers)
  }
}
