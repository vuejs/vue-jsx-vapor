use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Expression, Statement, Str};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::ir::index::InsertNodeIRNode;

pub fn gen_insert_node<'a>(oper: InsertNodeIRNode, context: &CodegenContext<'a>) -> Statement<'a> {
  let ast = context.ast;
  let InsertNodeIRNode {
    parent,
    elements,
    anchor,
    ..
  } = oper;

  let mut arguments = ArenaVec::new_in(ast);
  if elements.len() > 1 {
    arguments.push(
      Expression::new_array_expression(
        SPAN,
        ArenaVec::from_iter_in(
          elements.into_iter().map(|element| {
            Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{}", element), ast), ast)
              .into()
          }),
          ast,
        ),
        ast,
      )
      .into(),
    );
  } else {
    arguments.push(
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(&format!("_n{}", elements[0]), ast),
        ast,
      )
      .into(),
    )
  }

  arguments.push(
    Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{parent}"), ast), ast).into(),
  );

  if let Some(anchor) = anchor {
    arguments.push(
      Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{anchor}"), ast), ast).into(),
    );
  }

  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_insert"), ast),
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
