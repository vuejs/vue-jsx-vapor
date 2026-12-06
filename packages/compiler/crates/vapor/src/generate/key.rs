use common::expression::gen_getter;
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  BindingPattern, Expression, ExpressionStatement, Statement, Str, VariableDeclaration,
  VariableDeclarationKind, VariableDeclarator,
};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::block::gen_block;
use crate::generate::expression::gen_expression;
use crate::ir::index::BlockIRNode;
use crate::ir::index::KeyIRNode;
use crate::ir::index::SetBlockKeyIRNode;

pub fn gen_key<'a>(
  oper: KeyIRNode<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) -> Statement<'a> {
  let ast = context.ast;
  let KeyIRNode {
    id,
    value,
    block,
    slot_root,
    ..
  } = oper;

  let expr = gen_getter(gen_expression(value, context, None, false), ast);

  let _context_block = context_block as *mut BlockIRNode;
  let block_fn = gen_block(
    block,
    context,
    unsafe { &mut *_context_block },
    ArenaVec::new_in(ast),
  );

  let mut args = ArenaVec::from_array_in([expr.into(), block_fn.into()], ast);
  if slot_root {
    args.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  }

  let expression = Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_createKeyedFragment"), ast),
      ast,
    ),
    None,
    args,
    false,
    ast,
  );

  Statement::VariableDeclaration(VariableDeclaration::boxed(
    SPAN,
    VariableDeclarationKind::Const,
    ArenaVec::from_value_in(
      VariableDeclarator::new(
        SPAN,
        BindingPattern::new_binding_identifier(
          SPAN,
          Str::from_str_in(&format!("_n{}", id), ast),
          ast,
        ),
        None,
        Some(expression),
        false,
        ast,
      ),
      ast,
    ),
    false,
    ast,
  ))
}

pub fn gen_set_block_key<'a>(
  oper: SetBlockKeyIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;
  let SetBlockKeyIRNode { element, value } = oper;

  Statement::ExpressionStatement(ExpressionStatement::boxed(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setBlockKey"), ast),
        ast,
      ),
      None,
      ArenaVec::from_array_in(
        [
          Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{}", element), ast), ast)
            .into(),
          value.into(),
        ],
        ast,
      ),
      false,
      ast,
    ),
    ast,
  ))
}
