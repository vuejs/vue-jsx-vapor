use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Expression, ObjectProperty, ObjectPropertyKind, PropertyKey, Statement, Str};
use std::borrow::Cow;

use common::directive::Modifiers;
use common::expression::gen_getter;

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::expression::gen_expression;
use crate::ir::index::{SetDynamicEventsIRNode, SetEventIRNode};

pub fn gen_set_event<'a>(
  oper: SetEventIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;
  let SetEventIRNode {
    element,
    key,
    value,
    modifiers: Modifiers {
      options,
      keys,
      non_keys,
    },
    delegate,
    effect,
    ..
  } = oper;

  let key_content = if let Expression::StringLiteral(key) = &key {
    key.value.as_str().unwrap_or_default()
  } else {
    ""
  };
  let name = gen_expression(key, context, None, false);
  let event_options = if options.is_empty() && !effect {
    None
  } else {
    let mut properties = ArenaVec::new_in(ast);
    // if effect {
    //   properties.push(ObjectPropertyKind::ObjectProperty(
    //     ast.alloc_object_property(
    //       SPAN,
    //       PropertyKind::Init,
    //       PropertyKey::new_static_identifier(SPAN, Str::new_const("effect"), ast),
    //       Expression::new_boolean_literal(SPAN, true, ast),
    //       false,
    //       false,
    //       false,
    //     ),
    //   ))
    // }
    properties.extend(options.into_iter().map(|option| {
      ObjectPropertyKind::ObjectProperty(ObjectProperty::boxed(
        SPAN,
        PropertyKey::new_static_identifier(SPAN, Str::from_str_in(&option, ast), ast),
        Expression::new_boolean_literal(SPAN, true, ast),
        false,
        ast,
      ))
    }));
    Some(Expression::new_object_expression(SPAN, properties, ast))
  };
  let handler = gen_event_handler(context, vec![value], &keys, &non_keys, false);

  if delegate {
    // key is static
    context.options.delegates.borrow_mut().insert(key_content);
  }

  let mut arguments = ArenaVec::new_in(ast);
  arguments.push(
    Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{element}"), ast), ast).into(),
  );
  arguments.push(name.into());
  arguments.push(handler.into());
  if let Some(event_options) = event_options {
    arguments.push(event_options.into());
  }

  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(
          context.options.helper(if effect {
            "_onBinding"
          } else if delegate {
            "_delegate"
          } else {
            "_on"
          }),
          ast,
        ),
        ast,
      ),
      None,
      arguments,
      false,
      ast,
    ),
    ast,
  )
}

pub fn gen_event_handler<'a>(
  context: &'a CodegenContext<'a>,
  values: Vec<Expression<'a>>,
  keys: &[Cow<'a, str>],
  non_keys: &[Cow<'a, str>],
  // passed as component prop - need additional wrap
  extra_wrap: bool,
) -> Expression<'a> {
  let ast = context.ast;
  let mut values = values
    .into_iter()
    .map(|value| gen_expression(value, context, None, false));

  let mut handler_exp = if values.len() > 1 {
    Expression::new_array_expression(
      SPAN,
      ArenaVec::from_iter_in(values.map(|value| value.into()), ast),
      ast,
    )
  } else {
    values.next().unwrap()
  };

  if !non_keys.is_empty() {
    handler_exp = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_withModifiers"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          handler_exp.into(),
          Expression::new_array_expression(
            SPAN,
            ArenaVec::from_iter_in(
              non_keys.iter().map(|key| {
                Expression::new_string_literal(SPAN, Str::from_str_in(key, ast), None, ast).into()
              }),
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

  if !keys.is_empty() {
    handler_exp = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_withKeys"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          handler_exp.into(),
          Expression::new_array_expression(
            SPAN,
            ArenaVec::from_iter_in(
              keys.iter().map(|key| {
                Expression::new_string_literal(SPAN, Str::from_str_in(key, ast), None, ast).into()
              }),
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

  if extra_wrap {
    handler_exp = gen_getter(handler_exp, ast)
  }
  handler_exp
}

pub fn gen_set_dynamic_events<'a>(
  oper: SetDynamicEventsIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;
  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setDynamicEvents"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(&format!("_n{}", oper.element), ast),
            ast,
          )
          .into(),
          gen_expression(oper.value, context, None, false).into(),
        ],
        ast,
      ),
      false,
      ast,
    ),
    ast,
  )
}
