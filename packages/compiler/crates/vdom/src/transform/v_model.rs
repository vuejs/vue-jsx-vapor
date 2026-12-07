use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
  AssignmentOperator, AssignmentTarget, BinaryOperator, BindingPattern, Expression,
  FormalParameter, FormalParameterKind, FormalParameters, IdentifierReference, JSXAttribute,
  JSXAttributeValue, JSXElement, ObjectPropertyKind, PropertyKey, Str,
};
use oxc_span::{GetSpan, SPAN, Span};

use crate::transform::{
  DirectiveTransformResult, TransformContext, transform_element::build_directive_args,
};
use common::{
  check::is_simple_identifier,
  directive::{Directives, get_modifier_prop_name, resolve_directive},
  error::ErrorCodes,
};

pub fn transform_v_model<'a>(
  directives: &Directives<'a>,
  _dir: &'a mut JSXAttribute<'a>,
  node: &JSXElement<'a>,
  context: &'a TransformContext<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  let ast = context.ast;
  let dir_ref = _dir as *mut JSXAttribute;
  let Some(exp) = &mut unsafe { &mut *dir_ref }.value else {
    context.options.on_error.as_ref()(ErrorCodes::VModelNoExpression.message(), _dir.span);
    return None;
  };
  let mut dir = resolve_directive(_dir, context.ast);

  // we assume v-model directives are always parsed
  // (not artificially created by a transform)
  let (exp, has_scope_ref) = if let Some(exp) = dir.exp.as_mut()
    && let (exp, has_scope_ref, ..) = context.process_expression(exp)
    && (exp.get_inner_expression().is_identifier_reference()
      || exp.get_inner_expression().is_member_expression())
  {
    (exp, has_scope_ref)
  } else {
    context.options.on_error.as_ref()(ErrorCodes::VModelMalformedExpression.message(), exp.span());
    return None;
  };

  let tag = node
    .opening_element
    .name
    .get_identifier_name()
    .map(|name| name.as_str())
    .unwrap_or_default();
  let is_custom_element = directives.is_custom_element;
  let is_component = is_custom_element || directives.is_component;

  let arg_is_some = dir.arg.is_some();

  let prop_name = if let Some(arg) = dir.arg.as_ref() {
    // `v-model:foo` names a static prop, `v-model:[foo]` has to stay computed.
    // Only `dir.is_static` can tell them apart — the expression itself is the
    // same node either way.
    match arg {
      Expression::StringLiteral(literal) if dir.is_static => {
        PropertyKey::StaticStringLiteral(literal.clone_in(context.allocator))
      }
      arg => arg.clone_in(context.allocator).into(),
    }
  } else {
    PropertyKey::new_static_identifier(
      Span::new(dir.span.start, dir.span.start + 7),
      "modelValue",
      ast,
    )
  };

  // modelModifiers: { foo: true, "bar-baz": true }
  let modifiers = if !dir.modifiers.is_empty() && is_component {
    let modifiers = dir.modifiers.iter().map(|modifier| {
      ObjectPropertyKind::new_object_property(
        SPAN,
        PropertyKey::new_static_identifier(
          SPAN,
          Str::from_str_in(
            &if is_simple_identifier(modifier) {
              modifier.clone()
            } else {
              format!("\"{}\"", modifier)
            },
            ast,
          ),
          ast,
        ),
        Expression::new_boolean_literal(SPAN, true, ast),
        false,
        ast,
      )
    });
    let modifiers_key = if let Some(arg) = dir.arg.as_ref() {
      if let Expression::StringLiteral(arg) = arg {
        PropertyKey::new_static_identifier(
          SPAN,
          Str::from_str_in(
            &get_modifier_prop_name(arg.value.as_str().unwrap_or_default()),
            ast,
          ),
          ast,
        )
      } else {
        Expression::new_binary_expression(
          SPAN,
          arg.clone_in(context.allocator),
          BinaryOperator::Addition,
          Expression::new_string_literal(SPAN, "modifiers", None, ast),
          ast,
        )
        .into()
      }
    } else {
      PropertyKey::new_static_identifier(SPAN, "modelModifiers", ast)
    };
    Some(ObjectPropertyKind::new_object_property(
      SPAN,
      modifiers_key,
      Expression::new_object_expression(SPAN, ArenaVec::from_iter_in(modifiers, ast), ast),
      false,
      ast,
    ))
  } else {
    None
  };

  let event_name = if let Some(arg) = dir.arg.as_ref() {
    if let Expression::StringLiteral(_) = arg {
      PropertyKey::new_static_identifier(
        SPAN,
        Str::from_str_in(
          &format!(
            "\"onUpdate:{}\"",
            prop_name
              .name()
              .and_then(|name| name.into_cow_str())
              .unwrap_or_default()
          ),
          ast,
        ),
        ast,
      )
    } else {
      Expression::new_binary_expression(
        SPAN,
        Expression::new_string_literal(SPAN, "onUpdate:", None, ast),
        BinaryOperator::Addition,
        arg.clone_in(context.allocator),
        ast,
      )
      .into()
    }
  } else {
    PropertyKey::new_static_identifier(SPAN, "\"onUpdate:modelValue\"", ast)
  };

  let mut assignment_exp = Expression::new_arrow_function_expression(
    SPAN,
    false,
    None,
    FormalParameters::boxed(
      SPAN,
      FormalParameterKind::ArrowFormalParameters,
      ArenaVec::from_value_in(
        FormalParameter::new_plain(
          SPAN,
          BindingPattern::new_binding_identifier(SPAN, "$event", ast),
          ast,
        ),
        ast,
      ),
      None,
      ast,
    ),
    None,
    (Expression::new_assignment_expression(
      SPAN,
      AssignmentOperator::Assign,
      match exp.get_inner_expression() {
        Expression::Identifier(exp) => AssignmentTarget::AssignmentTargetIdentifier(
          IdentifierReference::boxed(exp.span, exp.name, ast),
        ),
        Expression::StaticMemberExpression(exp) => {
          AssignmentTarget::StaticMemberExpression(exp.clone_in(context.allocator))
        }
        Expression::ComputedMemberExpression(exp) => {
          AssignmentTarget::ComputedMemberExpression(exp.clone_in(context.allocator))
        }
        _ => unimplemented!(),
      },
      Expression::new_identifier(SPAN, "$event", ast),
      ast,
    ))
    .into(),
    ast,
  );

  // cache v-model handler if applicable (when it's not a computed member expression)
  if !*context.options.in_v_once.borrow() && !has_scope_ref {
    assignment_exp = context.cache(assignment_exp, false, false, false)
  }

  let mut props = vec![
    ObjectPropertyKind::new_object_property(
      SPAN,
      if let PropertyKey::StaticIdentifier(name) = &prop_name
        && !is_simple_identifier(&name.name)
      {
        PropertyKey::new_static_identifier(
          name.span,
          Str::from_str_in(&format!("\"{}\"", name.name), ast),
          ast,
        )
      } else {
        prop_name
      },
      if is_component {
        exp
      } else {
        let cloned = exp.clone_in(ast.allocator());
        dir.exp = Some(exp);
        cloned
      },
      false,
      ast,
    ),
    ObjectPropertyKind::new_object_property(SPAN, event_name, assignment_exp, false, ast),
  ];

  if let Some(modifiers) = modifiers {
    props.push(modifiers)
  }

  if is_component {
    return Some(DirectiveTransformResult {
      props,
      runtime: None,
      has_jsx: false,
    });
  }

  if arg_is_some {
    context.options.on_error.as_ref()(ErrorCodes::VModelArgOnElement.message(), dir.span);
  }

  let mut runtime_name = None;
  if matches!(tag, "input" | "textarea" | "select") || is_custom_element {
    let mut directive_to_use = "_vModelText";
    let mut is_invalid_type = false;
    if tag == "input" || is_custom_element {
      if let Some(_type) = directives._type.as_ref() {
        let value = &_type.value;
        if let Some(JSXAttributeValue::ExpressionContainer(_)) = value {
          // type={foo}
          directive_to_use = "_vModelDynamic"
        } else if let Some(JSXAttributeValue::StringLiteral(value)) = value {
          match value.value.as_str().unwrap_or_default() {
            "radio" => directive_to_use = "_vModelRadio",
            "checkbox" => directive_to_use = "_vModelCheckbox",
            "file" => {
              is_invalid_type = true;
              context.options.on_error.as_ref()(
                ErrorCodes::VModelOnFileInputElement.message(),
                node.span,
              );
            }
            // text type
            _ => check_duplicated_value(directives, context),
          }
        }
      } else if directives.has_dynamic_key_v_bind {
        // element has bindings with dynamic keys, which can possibly contain "type".
        directive_to_use = "_vModelDynamic";
      } else {
        // text type
        check_duplicated_value(directives, context)
      }
    } else if tag == "select" {
      directive_to_use = "_vModelSelect"
    } else {
      // textarea
      check_duplicated_value(directives, context)
    }
    // inject runtime directive
    // by returning the helper symbol via needRuntime
    // the import will replaced a resolveDirective call.
    if !is_invalid_type {
      runtime_name = Some(context.options.helper(directive_to_use));
    }
  } else if !is_custom_element {
    context.options.on_error.as_ref()(ErrorCodes::VModelOnInvalidElement.message(), node.span)
  }

  // native vmodel doesn't need the `modelValue` props since they are also
  // passed to the runtime as `binding.value`. removing it reduces code size.
  if !is_custom_element {
    props = props
      .into_iter()
      .filter(|p| {
        if let ObjectPropertyKind::ObjectProperty(p) = p
          && let PropertyKey::StaticIdentifier(key) = &p.key
          && key.name == "modelValue"
        {
          false
        } else {
          true
        }
      })
      .collect::<Vec<_>>();
  }

  Some(DirectiveTransformResult {
    props,
    runtime: runtime_name.map(|runtime_name| build_directive_args(dir, context, runtime_name)),
    has_jsx: false,
  })
}

fn check_duplicated_value(directives: &Directives, context: &TransformContext) {
  if let Some(value) = directives.value.as_ref()
    && !matches!(value.value, Some(JSXAttributeValue::StringLiteral(_)))
  {
    context.options.on_error.as_ref()(ErrorCodes::VModelUnnecessaryValue.message(), value.span);
  }
}
