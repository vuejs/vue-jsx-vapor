use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, FunctionBody, JSXAttribute,
  JSXAttributeName, JSXAttributeValue, ObjectPropertyKind, PropertyKey, Str,
};
use std::borrow::Cow;

use common::{
  check::{is_keyboard_event, is_simple_identifier},
  directive::{Modifiers, resolve_modifiers},
  error::ErrorCodes,
  text::capitalize,
};

use oxc_span::SPAN;

use crate::transform::{DirectiveTransformResult, TransformContext};

pub fn transform_v_on<'a>(
  dir: &'a mut JSXAttribute<'a>,
  context: &'a TransformContext<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  let ast = context.ast;

  let (name, name_loc) = match &dir.name {
    JSXAttributeName::Identifier(name) => (name.name.as_ref(), name.span),
    JSXAttributeName::NamespacedName(name) => {
      (name.span.source_text(context.source_text), name.span)
    }
  };
  let replaced = format!("{}{}", name[2..3].to_lowercase(), &name[3..]);
  let mut splited = replaced.split("_").collect::<Vec<_>>();
  let mut event_name = Cow::Borrowed(splited.remove(0));
  let modifiers = splited;

  let value = &mut dir.value;
  if value.is_none() && modifiers.is_empty() {
    context.options.on_error.as_ref()(ErrorCodes::VOnNoExpression.message(), dir.span);
  }

  if event_name.starts_with("vue:") {
    event_name = Cow::Owned(format!(
      "vnode{}",
      capitalize(Cow::Borrowed(&event_name[4..]))
    ));
  }

  let mut should_cache =
    context.options.optimize && value.is_none() && !*context.options.in_v_once.borrow();
  let mut has_jsx = false;
  // handler processing
  let mut exp = if let Some(JSXAttributeValue::ExpressionContainer(value)) = value {
    let (exp, has_scope_ref, has_this, _has_jsx) =
      context.process_expression(value.expression.to_expression_mut());
    has_jsx = _has_jsx;
    should_cache = context.options.optimize
      && !(exp.is_member_expression() || matches!(exp, Expression::Identifier(_)))
      && !(*context.options.in_v_once.borrow() || has_scope_ref || has_this);
    exp
  } else {
    Expression::new_arrow_function_expression(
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
      ArrowFunctionBody::FunctionBody(FunctionBody::boxed(
        SPAN,
        ArenaVec::new_in(ast),
        ArenaVec::new_in(ast),
        ast,
      )),
      ast,
    )
  };

  if !modifiers.is_empty() {
    let Modifiers {
      keys: key_modifiers,
      non_keys: non_key_modifiers,
      options: event_option_modifiers,
    } = resolve_modifiers(&event_name, modifiers);

    let is_static_click = event_name == "click";

    // normalize click.right and click.middle since they don't actually fire
    if non_key_modifiers
      .iter()
      .any(|modifier| modifier == "middle")
      && is_static_click
    {
      event_name = Cow::Borrowed("mouseup")
    }
    if non_key_modifiers.iter().any(|modifier| modifier == "right") && is_static_click {
      event_name = Cow::Borrowed("contextmenu");
    }

    if !non_key_modifiers.is_empty() {
      exp = Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(context.options.helper("_withModifiers"), ast),
          ast,
        ),
        None,
        ArenaVec::from_array_in(
          [
            exp.into(),
            Expression::new_array_expression(
              SPAN,
              ArenaVec::from_iter_in(
                non_key_modifiers.iter().map(|modifier| {
                  Expression::new_string_literal(SPAN, Str::from_str_in(modifier, ast), None, ast)
                    .into()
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

    if !key_modifiers.is_empty() && is_keyboard_event(&event_name) {
      exp = Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(context.options.helper("_withKeys"), ast),
          ast,
        ),
        None,
        ArenaVec::from_array_in(
          [
            exp.into(),
            Expression::new_array_expression(
              SPAN,
              ArenaVec::from_iter_in(
                key_modifiers.into_iter().map(|key| {
                  Expression::new_string_literal(SPAN, Str::from_str_in(&key, ast), None, ast)
                    .into()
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
      );
    }

    if !event_option_modifiers.is_empty() {
      let modifier_postfix = event_option_modifiers
        .into_iter()
        .map(capitalize)
        .collect::<Vec<_>>()
        .join("");
      event_name = Cow::Owned(format!("{}{}", event_name, modifier_postfix));
    }
  }

  if should_cache {
    exp = context.cache(exp, false, false, false)
  }

  let mut on_event_name = format!("on{}", capitalize(event_name));
  if !is_simple_identifier(&on_event_name) {
    on_event_name = format!("\"{}\"", on_event_name);
  }
  Some(DirectiveTransformResult {
    props: vec![ObjectPropertyKind::new_object_property(
      SPAN,
      PropertyKey::new_static_identifier(name_loc, Str::from_str_in(&on_event_name, ast), ast),
      exp,
      false,
      ast,
    )],
    runtime: None,
    has_jsx,
  })
}
