use common::text::get_text_like_value;
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  Argument, BindingPattern, Expression, Statement, Str, VariableDeclaration,
  VariableDeclarationKind, VariableDeclarator,
};

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::expression::gen_expression;
use crate::ir::index::CreateNodesIRNode;
use crate::ir::index::GetTextChildIRNode;
use crate::ir::index::SetNodesIRNode;
use crate::ir::index::SetTextIRNode;
use common::check::is_constant_node;

pub fn gen_set_text<'a>(oper: SetTextIRNode<'a>, context: &'a CodegenContext<'a>) -> Statement<'a> {
  let ast = context.ast;
  let SetTextIRNode {
    element,
    values,
    generated,
    ..
  } = oper;
  let mut arguments = ArenaVec::new_in(ast);
  arguments.push(
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(
        &format!("{}{}", if generated { "_x" } else { "_n" }, element),
        ast,
      ),
      ast,
    )
    .into(),
  );
  combine_values(&mut arguments, values, context, true, true);
  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setText"), ast),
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

pub fn gen_get_text_child<'a>(
  oper: GetTextChildIRNode,
  context: &CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;

  Statement::VariableDeclaration(VariableDeclaration::boxed(
    SPAN,
    VariableDeclarationKind::Const,
    ArenaVec::from_value_in(
      VariableDeclarator::new(
        SPAN,
        BindingPattern::new_binding_identifier(
          SPAN,
          Str::from_str_in(&format!("_x{}", oper.parent), ast),
          ast,
        ),
        None,
        Some(Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_txt"), ast),
            ast,
          ),
          None,
          ArenaVec::from_value_in(
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(&format!("_n{}", oper.parent), ast),
              ast,
            )
            .into(),
            ast,
          ),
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
  ))
}

pub fn gen_set_nodes<'a>(
  oper: SetNodesIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;

  let SetNodesIRNode {
    element,
    values,
    generated,
    once,
    ..
  } = oper;

  let mut arguments = ArenaVec::new_in(ast);
  arguments.push(
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(
        &format!("{}{}", if generated { "_x" } else { "_n" }, element),
        ast,
      ),
      ast,
    )
    .into(),
  );
  combine_values(&mut arguments, values, context, once, false);

  Statement::new_expression_statement(
    SPAN,
    Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_setNodes"), ast),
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

pub fn gen_create_nodes<'a>(
  oper: CreateNodesIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;

  let CreateNodesIRNode {
    id, values, once, ..
  } = oper;

  let mut arguments = ArenaVec::new_in(ast);
  combine_values(&mut arguments, values, context, once, false);

  Statement::VariableDeclaration(VariableDeclaration::boxed(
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
            Str::from_str_in(context.options.helper("_createNodes"), ast),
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
  ))
}

fn combine_values<'a>(
  arguments: &mut oxc_allocator::Vec<'a, Argument<'a>>,
  values: Vec<Expression<'a>>,
  context: &'a CodegenContext<'a>,
  once: bool,
  is_set_text: bool,
) {
  let ast = context.ast;

  for value in values {
    let should_wrap = !once
      && !is_set_text
      && !matches!(value, Expression::StringLiteral(_))
      && !is_constant_node(&value);
    let literal_expression_value = get_text_like_value(&value);
    let exp = gen_expression(value, context, None, should_wrap);
    if is_set_text && literal_expression_value.is_none() {
      // dynamic, wrap with toDisplayString
      arguments.push(
        Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_toDisplayString"), ast),
            ast,
          ),
          None,
          ArenaVec::from_value_in(exp.into(), ast),
          false,
          ast,
        )
        .into(),
      )
    } else {
      arguments.push(exp.into());
    }
  }
}
