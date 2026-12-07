use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
  AssignmentOperator, AssignmentTarget, Expression, FormalParameterKind, FormalParameters,
  IdentifierReference, Str,
};

use oxc_span::{GetSpan, GetSpanMut, SPAN, Span};

use crate::generate::CodegenContext;

use common::{expression::get_constant_expression_text, walk_mut::WalkIdentifiersMut};

pub fn gen_expression<'a>(
  mut expression: Expression<'a>,
  context: &'a CodegenContext<'a>,
  assignment: Option<Expression<'a>>,
  need_wrap: bool,
) -> Expression<'a> {
  let ast = context.ast;

  if let Expression::StringLiteral(_) = expression {
    return expression;
  }

  let span = expression.span();
  if let Some(content) = get_constant_expression_text(&expression, context.options) {
    return if let Some(assignment) = assignment {
      Expression::new_assignment_expression(
        span,
        AssignmentOperator::Assign,
        AssignmentTarget::AssignmentTargetIdentifier(IdentifierReference::boxed(
          span,
          Str::from_str_in(&content, ast),
          ast,
        )),
        assignment,
        ast,
      )
    } else {
      Expression::new_identifier(span, Str::from_str_in(&content, ast), ast)
    };
  }

  WalkIdentifiersMut::new(
    Box::new(|id, _| Some(gen_identifier(id.name.as_str(), context, id.span, None))),
    context.options,
  )
  .visit(&mut expression);
  if let Some(assignment) = assignment {
    let span = expression.span();
    expression = Expression::new_assignment_expression(
      span,
      AssignmentOperator::Assign,
      match expression.into_inner_expression() {
        Expression::Identifier(id) => AssignmentTarget::AssignmentTargetIdentifier(id),
        Expression::StaticMemberExpression(id) => AssignmentTarget::StaticMemberExpression(id),
        Expression::ComputedMemberExpression(id) => AssignmentTarget::ComputedMemberExpression(id),
        Expression::PrivateFieldExpression(id) => AssignmentTarget::PrivateFieldExpression(id),
        _ => unimplemented!(),
      },
      assignment,
      ast,
    );
  }

  if need_wrap {
    expression = Expression::new_arrow_function_expression(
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
      expression.into(),
      ast,
    );
  }
  expression
}

pub fn gen_identifier<'a>(
  name: &'a str,
  context: &'a CodegenContext<'a>,
  loc: Span,
  assignment: Option<Expression<'a>>,
) -> Expression<'a> {
  let ast = context.ast;
  let replacement = {
    let identifiers = context.identifiers.borrow();
    match identifiers.get(name).and_then(|ids| ids.last()) {
      // shadowed by a parameter of the same name - keep the name as is
      Some(None) => return plain_identifier(name, context, loc, assignment),
      Some(Some(expression)) => Some(expression.clone_in(ast.allocator())),
      None => None,
    }
  };
  if let Some(mut replacement) = replacement {
    *replacement.span_mut() = loc;
    // the replacement may itself reference a name needing resolution (an outer
    // loop alias used as a default). It is popped first so a self reference
    // falls back to the name itself instead of recursing.
    if let Some(popped) = context.pop_identifier(name) {
      let resolved = gen_expression(replacement, context, assignment, false);
      context.push_identifier(name, popped);
      return resolved;
    }
  }

  plain_identifier(name, context, loc, assignment)
}

fn plain_identifier<'a>(
  name: &str,
  context: &'a CodegenContext<'a>,
  loc: Span,
  assignment: Option<Expression<'a>>,
) -> Expression<'a> {
  let ast = context.ast;
  if let Some(assignment) = assignment {
    Expression::new_assignment_expression(
      loc,
      AssignmentOperator::Assign,
      AssignmentTarget::AssignmentTargetIdentifier(IdentifierReference::boxed(
        loc,
        Str::from_str_in(name, ast),
        ast,
      )),
      assignment,
      ast,
    )
  } else {
    Expression::new_identifier(loc, Str::from_str_in(name, ast), ast)
  }
}
