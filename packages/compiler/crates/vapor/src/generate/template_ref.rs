use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Expression, Statement, Str};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::expression::gen_expression;
use crate::ir::index::SetTemplateRefIRNode;

pub fn gen_set_template_ref<'a>(
  oper: SetTemplateRefIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;

  let SetTemplateRefIRNode {
    element,
    value,
    ref_for,
    ..
  } = oper;

  let mut arguments = ArenaVec::new_in(ast);
  arguments.push(
    Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{element}"), ast), ast).into(),
  );
  arguments.push(gen_expression(value, context, None, false).into());

  if ref_for {
    arguments.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  }

  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(SPAN, Str::new_const("_setTemplateRef"), ast), // will be generated in root scope
      None,
      arguments,
      false,
      ast,
    ),
    ast,
  )
}
