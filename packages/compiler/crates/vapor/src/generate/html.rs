use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Expression, Statement, Str};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::expression::gen_expression;
use crate::ir::index::SetHtmlIRNode;

pub fn gen_set_html<'a>(oper: SetHtmlIRNode<'a>, context: &'a CodegenContext<'a>) -> Statement<'a> {
  let ast = context.ast;
  let SetHtmlIRNode { value, element, .. } = oper;

  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setHtml"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{element}",), ast), ast)
            .into(),
          gen_expression(value, context, None, false).into(),
        ],
        ast,
      ),
      false,
      ast,
    ),
    ast,
  )
}
