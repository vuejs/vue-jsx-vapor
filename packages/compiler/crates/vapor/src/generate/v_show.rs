use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Expression, FormalParameterKind, FormalParameters, Str};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::expression::gen_expression;
use crate::ir::index::DirectiveIRNode;

pub fn gen_v_show<'a>(
  oper: DirectiveIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Expression<'a> {
  let ast = context.ast;
  let DirectiveIRNode { dir, element, .. } = oper;

  Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_applyVShow"), ast),
      ast,
    ),
    None,
    ArenaVec::from_array_in(
      [
        Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{element}"), ast), ast)
          .into(),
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
          (gen_expression(dir.exp.unwrap(), context, None, false)).into(),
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
