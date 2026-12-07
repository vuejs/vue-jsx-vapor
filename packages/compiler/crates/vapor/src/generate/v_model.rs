use common::directive::DirectiveNode;
use common::expression::gen_getter;
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
  BindingPattern, Expression, FormalParameter, FormalParameterKind, FormalParameters, Str,
};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::directive::gen_directive_modifiers;
use crate::generate::expression::gen_expression;
use crate::ir::index::DirectiveIRNode;

// This is only for built-in v-model on native elements.
pub fn gen_v_model<'a>(
  oper: DirectiveIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  let DirectiveIRNode {
    model_type,
    element,
    dir: DirectiveNode { exp, modifiers, .. },
    ..
  } = oper;
  let Some(exp) = exp else {
    unreachable!();
  };

  Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(
        context
          .options
          .helper(match model_type.unwrap_or_default() {
            "text" => "_applyTextModel",
            "radio" => "_applyRadioModel",
            "checkbox" => "_applyCheckboxModel",
            "select" => "_applySelectModel",
            "dynamic" => "_applyDynamicModel",
            _ => panic!("Unsupported model type"),
          }),
        ast,
      ),
      ast,
    ),
    None,
    ArenaVec::from_iter_in(
      [
        Some(
          Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{element}"), ast), ast)
            .into(),
        ),
        // getter
        Some(
          gen_getter(
            gen_expression(exp.clone_in(ast.allocator()), context, None, false),
            ast,
          )
          .into(),
        ),
        // setter
        Some(gen_model_handler(exp, context).into()),
        // modifiers
        if !modifiers.is_empty() {
          Some(Expression::ObjectExpression(gen_directive_modifiers(modifiers, ast)).into())
        } else {
          None
        },
      ]
      .into_iter()
      .flatten(),
      ast,
    ),
    false,
    ast,
  )
}

pub fn gen_model_handler<'a>(
  exp: Expression<'a>,
  context: &'a CodegenContext<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  Expression::new_arrow_function_expression(
    SPAN,
    false,
    None,
    FormalParameters::boxed(
      SPAN,
      FormalParameterKind::ArrowFormalParameters,
      ArenaVec::from_value_in(
        FormalParameter::new_plain(
          SPAN,
          BindingPattern::new_binding_identifier(SPAN, "_value", ast),
          ast,
        ),
        ast,
      ),
      None,
      ast,
    ),
    None,
    (gen_expression(
      exp,
      context,
      Some(Expression::new_identifier(
        SPAN,
        Str::new_const("_value"),
        ast,
      )),
      false,
    ))
    .into(),
    ast,
  )
}
