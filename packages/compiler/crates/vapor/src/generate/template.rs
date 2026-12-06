use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
  Argument, AssignmentOperator, BindingPattern, Expression, SimpleAssignmentTarget, Statement, Str,
  VariableDeclaration, VariableDeclarationKind, VariableDeclarator,
};
use std::cell::RefCell;
use std::mem;
use std::rc::Rc;

use oxc_span::SPAN;

use crate::generate::CodegenContext;
use crate::generate::block::FlushBeforeDynamic;
use crate::generate::operation::gen_operation_with_insertion_state;
use crate::ir::index::BlockIRNode;
use crate::ir::index::DynamicAccess;
use crate::ir::index::IRDynamicAccess;
use crate::ir::index::IRDynamicInfo;

pub fn gen_self<'a>(
  statements: &mut oxc_allocator::Vec<'a, Statement<'a>>,
  mut dynamic: IRDynamicInfo<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  flush_before_dynamic: Rc<RefCell<FlushBeforeDynamic<'a>>>,
) {
  flush_before_dynamic.borrow_mut().as_mut()(&mut dynamic, statements);
  let ast = context.ast;
  let IRDynamicInfo {
    id,
    children,
    template,
    operation,
    has_dynamic_child,
    ..
  } = dynamic;

  if let Some(id) = id
    && let Some(template) = template
  {
    statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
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
            Expression::new_identifier(SPAN, Str::from_str_in(&format!("_t{template}"), ast), ast),
            None,
            ArenaVec::new_in(ast),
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
    )));
  }

  if let Some(operation) = operation {
    let _context_block = context_block as *mut BlockIRNode;
    gen_operation_with_insertion_state(statements, *operation, context, unsafe {
      &mut *_context_block
    });
  }

  if has_dynamic_child {
    gen_children(
      statements,
      children,
      context,
      context_block,
      statements.len(),
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(format!("_n{}", id.unwrap_or(0)).as_str(), ast),
        ast,
      ),
      Rc::clone(&flush_before_dynamic),
    );
  }
}

fn gen_children<'a>(
  statements: &mut oxc_allocator::Vec<'a, Statement<'a>>,
  mut children: Vec<IRDynamicInfo<'a>>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  mut statement_index: usize,
  from: Expression<'a>,
  flush_before_dynamic: Rc<RefCell<FlushBeforeDynamic<'a>>>,
) -> usize {
  let ast = context.ast;
  // the variable of the previous access: adjacent lookups chain off it and
  // placeholders may reassign it
  let mut prev: Option<String> = None;

  let _context_block = context_block as *mut BlockIRNode;
  let mut block_statement_count = 0;
  let from = &from;

  for mut child in children.drain(..) {
    let Some(access) = child.access else {
      gen_self(
        statements,
        child,
        context,
        unsafe { &mut *_context_block },
        Rc::clone(&flush_before_dynamic),
      );
      continue;
    };

    let access_path = gen_access_path(
      context,
      from.clone_in(ast.allocator()),
      &access,
      prev.as_deref(),
      child.is_text,
    );

    match access.kind {
      // no variable: the lookup is written into the only descendant access
      DynamicAccess::Inline => {
        let inserted = gen_children(
          statements,
          mem::take(&mut child.children),
          context,
          unsafe { &mut *_context_block },
          statement_index,
          access_path,
          Rc::clone(&flush_before_dynamic),
        );
        statement_index += inserted;
        block_statement_count += inserted;
        continue;
      }
      DynamicAccess::InlineReuse => {
        let inserted = gen_children(
          statements,
          mem::take(&mut child.children),
          context,
          unsafe { &mut *_context_block },
          statement_index,
          Expression::new_parenthesized_expression(
            SPAN,
            Expression::new_assignment_expression(
              SPAN,
              AssignmentOperator::Assign,
              SimpleAssignmentTarget::new_assignment_target_identifier(
                SPAN,
                Str::from_str_in(prev.as_deref().unwrap(), ast),
                ast,
              )
              .into(),
              access_path,
              ast,
            ),
            ast,
          ),
          Rc::clone(&flush_before_dynamic),
        );
        statement_index += inserted;
        block_statement_count += inserted;
        continue;
      }
      DynamicAccess::Reuse => {
        let variable = prev.clone().unwrap();
        statements.insert(
          statement_index,
          Statement::new_expression_statement(
            SPAN,
            Expression::new_assignment_expression(
              SPAN,
              AssignmentOperator::Assign,
              SimpleAssignmentTarget::new_assignment_target_identifier(
                SPAN,
                Str::from_str_in(&variable, ast),
                ast,
              )
              .into(),
              access_path,
              ast,
            ),
            ast,
          ),
        );
        statement_index += 1;
        block_statement_count += 1;
      }
      DynamicAccess::Placeholder => {
        // p for "placeholder" variables that are meant for possible reuse by
        // other access paths
        let temp_id = context_block.temp_id;
        context_block.temp_id = temp_id + 1;
        let variable = format!("_p{temp_id}");
        prev = Some(variable.clone());
        statements.insert(
          statement_index,
          Statement::VariableDeclaration(VariableDeclaration::boxed(
            SPAN,
            VariableDeclarationKind::Let,
            ArenaVec::from_value_in(
              VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&variable, ast), ast),
                None,
                Some(access_path),
                false,
                ast,
              ),
              ast,
            ),
            false,
            ast,
          )),
        );
        statement_index += 1;
        block_statement_count += 1;
      }
      DynamicAccess::Reference => {
        let variable = format!("_n{}", access.id.unwrap());
        prev = Some(variable.clone());
        statements.insert(
          statement_index,
          Statement::VariableDeclaration(VariableDeclaration::boxed(
            SPAN,
            VariableDeclarationKind::Const,
            ArenaVec::from_value_in(
              VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&variable, ast), ast),
                None,
                Some(access_path),
                false,
                ast,
              ),
              ast,
            ),
            false,
            ast,
          )),
        );
        statement_index += 1;
        block_statement_count += 1;
      }
    }

    // A child created by its own operation (component, block, createElement-
    // backed element) owns its subtree through gen_self; only children that
    // sit in the parent template are descended into from here.
    if child.operation.is_some() {
      gen_self(
        statements,
        child,
        context,
        unsafe { &mut *_context_block },
        Rc::clone(&flush_before_dynamic),
      );
    } else if child.has_dynamic_child {
      let inserted = gen_children(
        statements,
        mem::take(&mut child.children),
        context,
        unsafe { &mut *_context_block },
        statement_index,
        Expression::new_identifier(SPAN, Str::from_str_in(prev.as_deref().unwrap(), ast), ast),
        Rc::clone(&flush_before_dynamic),
      );
      statement_index += inserted;
      block_statement_count += inserted;
    }
  }

  block_statement_count
}

// Build one DOM lookup path: an adjacent sibling walks from the previous
// access with `_next`, otherwise the lookup starts over from the parent with
// `_child` or `_nthChild`. `is_text` appends a hint so a missing SSR text node
// is seeded in place.
fn gen_access_path<'a>(
  context: &CodegenContext<'a>,
  from: Expression<'a>,
  access: &IRDynamicAccess,
  prev: Option<&str>,
  is_text: bool,
) -> Expression<'a> {
  let ast = context.ast;
  if access.adjacent {
    return gen_access_call(
      context,
      "_next",
      vec![Expression::new_identifier(
        SPAN,
        Str::from_str_in(prev.unwrap(), ast),
        ast,
      )],
      is_text,
    );
  }

  if access.index == 0 {
    return gen_access_call(context, "_child", vec![from], is_text);
  }

  // adjacent to the first child: chain off it instead of an indexed lookup
  if access.index == 1 {
    let first_child = gen_access_call(context, "_child", vec![from], false);
    return gen_access_call(context, "_next", vec![first_child], is_text);
  }

  gen_access_call(
    context,
    "_nthChild",
    vec![
      from,
      Expression::new_numeric_literal(SPAN, access.index as f64, None, ast),
    ],
    is_text,
  )
}

fn gen_access_call<'a>(
  context: &CodegenContext<'a>,
  helper: &'static str,
  args: Vec<Expression<'a>>,
  is_text: bool,
) -> Expression<'a> {
  let ast = context.ast;
  let mut arguments: oxc_allocator::Vec<'a, Argument<'a>> = ArenaVec::new_in(ast);
  for arg in args {
    arguments.push(arg.into());
  }
  if is_text {
    arguments.push(Expression::new_boolean_literal(SPAN, true, ast).into());
  }
  Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper(helper), ast),
      ast,
    ),
    None,
    arguments,
    false,
    ast,
  )
}
