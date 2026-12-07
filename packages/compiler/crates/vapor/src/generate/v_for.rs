use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
  Argument, ArrowFunctionBody, ArrowFunctionExpression, BinaryExpression, BinaryOperator,
  BindingPattern, Expression, FormalParameter, FormalParameterKind, FormalParameters, FunctionBody,
  IdentifierName, MemberExpression, Statement, Str, VariableDeclaration, VariableDeclarationKind,
  VariableDeclarator,
};
use rustc_hash::FxHashMap as HashMap;
use std::mem;

use common::{
  expression::{gen_getter, is_globally_allowed},
  patch_flag::VaporVForFlags,
  walk::WalkIdentifiers,
};

use oxc_ast_visit::Visit;
use oxc_span::{GetSpan, SPAN, Span};

use crate::{
  generate::{
    CodegenContext, block::gen_block_content, expression::gen_expression, operation::gen_operation,
  },
  ir::index::{BlockIRNode, ForIRNode, IRDynamicInfo, IREffect, OperationNode},
};

pub fn gen_for<'a>(
  statements: &mut oxc_allocator::Vec<'a, Statement<'a>>,
  oper: ForIRNode<'a>,
  context: &'a CodegenContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) {
  let ast = context.ast;
  let ForIRNode {
    source,
    mut value,
    mut key,
    mut index,
    id,
    key_prop,
    mut render,
    once,
    component,
    only_child,
    slot_root,
    wrapped_rows,
    ..
  } = oper;

  let key_span = key.as_ref().map(|key| key.span()).unwrap_or(SPAN);
  let index_span = index.as_ref().map(|index| index.span()).unwrap_or(SPAN);

  let source_expr = gen_getter(gen_expression(source, context, None, false), ast);

  let (depth, exit_scope) = context.enter_scope();
  let item_var = format!("_for_item{depth}");
  let mut id_map = context.parse_value_destructure(
    value.as_mut(),
    MemberExpression::new_static_member_expression(
      SPAN,
      Expression::new_identifier(SPAN, Str::from_str_in(&item_var, ast), ast),
      IdentifierName::new(SPAN, "value", ast),
      false,
      ast,
    )
    .into(),
  );

  let mut args: Vec<String> = vec![];
  args.push(item_var);
  // key/index are aliases too, so they go through the same destructure walk as value
  if key.is_some() {
    let key_var = format!("_for_key{depth}");
    id_map.extend(
      context.parse_value_destructure(
        key.as_mut(),
        MemberExpression::new_static_member_expression(
          key_span,
          Expression::new_identifier(SPAN, Str::from_str_in(&key_var, ast), ast),
          IdentifierName::new(SPAN, "value", ast),
          false,
          ast,
        )
        .into(),
      ),
    );
    args.push(key_var);
  }
  if index.is_some() {
    let index_var = format!("_for_index{depth}");
    id_map.extend(
      context.parse_value_destructure(
        index.as_mut(),
        MemberExpression::new_static_member_expression(
          index_span,
          Expression::new_identifier(SPAN, Str::from_str_in(&index_var, ast), ast),
          IdentifierName::new(SPAN, "value", ast),
          false,
          ast,
        )
        .into(),
      ),
    );
    args.push(index_var);
  }

  let (effect_patterns, selector_patterns, key_only_binding_patterns) =
    match_patterns(&mut render, &key_prop, &id_map, context);
  // in the `:key` callback the aliases are parameters, so they shadow any outer
  // loop binding of the same name
  let self_id_map = id_map
    .keys()
    .map(|id| (*id, None))
    .collect::<HashMap<_, _>>();
  let key_prop_for_effects = if !selector_patterns.is_empty() {
    key_prop.as_ref().map(|expr| expr.clone_in(ast.allocator()))
  } else {
    None
  };
  let mut selector_declarations = ArenaVec::new_in(ast);

  let selector_patterns_len = selector_patterns.len();
  let mut on_reset_calls = ArenaVec::new_in(ast);
  for (i, selector) in selector_patterns.into_iter().enumerate() {
    let selector_name = Str::from_str_in(
      &if selector_patterns_len > 1 {
        format!("_selector{id}_{i}")
      } else {
        format!("_selector{id}")
      },
      ast,
    );
    selector_declarations.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
      SPAN,
      VariableDeclarationKind::Const,
      ArenaVec::from_value_in(
        VariableDeclarator::new(
          SPAN,
          BindingPattern::new_binding_identifier(SPAN, selector_name, ast),
          None,
          Some(Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(context.options.helper("_createSelector"), ast),
              ast,
            ),
            None,
            ArenaVec::from_value_in(
              gen_getter(gen_expression(selector, context, None, false), ast).into(),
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
    )));
    on_reset_calls.push(Statement::new_expression_statement(
      SPAN,
      Expression::new_call_expression(
        SPAN,
        MemberExpression::new_static_member_expression(
          SPAN,
          Expression::new_identifier(SPAN, Str::from_str_in(&format!("_n{}", id), ast), ast),
          IdentifierName::new(SPAN, "onReset", ast),
          false,
          ast,
        )
        .into(),
        None,
        ArenaVec::from_value_in(
          MemberExpression::new_static_member_expression(
            SPAN,
            Expression::new_identifier(SPAN, selector_name, ast),
            IdentifierName::new(SPAN, "reset", ast),
            false,
            ast,
          )
          .into(),
          ast,
        ),
        false,
        ast,
      ),
      ast,
    ));
  }

  let fragment_block = is_fragment_block(&render);
  let single_node_block = !component && is_single_node_block(&render);

  let block_fn = context.with_id(
    || {
      Expression::new_arrow_function_expression(
        SPAN,
        false,
        None,
        FormalParameters::boxed(
          SPAN,
          FormalParameterKind::ArrowFormalParameters,
          ArenaVec::from_iter_in(
            args.into_iter().map(|arg| {
              FormalParameter::new_plain(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, Str::from_str_in(&arg, ast), ast),
                ast,
              )
            }),
            ast,
          ),
          None,
          ast,
        ),
        None,
        ArrowFunctionBody::FunctionBody(FunctionBody::boxed(
          SPAN,
          ArenaVec::new_in(ast),
          if !effect_patterns.is_empty() || !key_only_binding_patterns.is_empty() {
            gen_block_content(
              Some(render),
              context,
              context_block,
              Some(Box::new(move |statements, context_block| {
                for (i, effect) in effect_patterns.into_iter().enumerate() {
                  let mut body = ArenaVec::new_in(ast);
                  for oper in effect.operations {
                    let _context_block = context_block as *mut BlockIRNode;
                    gen_operation(&mut body, oper, context, unsafe { &mut *_context_block });
                  }
                  statements.push(Statement::new_expression_statement(
                    SPAN,
                    Expression::new_call_expression(
                      SPAN,
                      Expression::new_identifier(
                        SPAN,
                        Str::from_str_in(
                          &if selector_patterns_len > 1 {
                            format!("_selector{id}_{i}")
                          } else {
                            format!("_selector{id}")
                          },
                          ast,
                        ),
                        ast,
                      ),
                      None,
                      ArenaVec::from_array_in(
                        [
                          gen_expression(
                            key_prop_for_effects
                              .as_ref()
                              .map(|i| i.clone_in(ast.allocator()))
                              .unwrap(),
                            context,
                            None,
                            false,
                          )
                          .into(),
                          Argument::ArrowFunctionExpression(ArrowFunctionExpression::boxed(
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
                            ArrowFunctionBody::FunctionBody(FunctionBody::boxed(
                              SPAN,
                              ArenaVec::new_in(ast),
                              body,
                              ast,
                            )),
                            ast,
                          )),
                        ],
                        ast,
                      ),
                      false,
                      ast,
                    ),
                    ast,
                  ));
                }

                for effect in key_only_binding_patterns {
                  for oper in effect.operations {
                    let _context_block = context_block as *mut BlockIRNode;
                    gen_operation(statements, oper, context, unsafe { &mut *_context_block })
                  }
                }
              })),
            )
          } else {
            gen_block_content(Some(render), context, context_block, None)
          },
          ast,
        )),
        ast,
      )
    },
    id_map,
  );
  exit_scope();

  let mut flags = 0;
  if only_child {
    flags |= VaporVForFlags::FastRemove as i32;
  }
  if component {
    flags |= VaporVForFlags::IsComponent as i32;
  }
  if fragment_block {
    flags |= VaporVForFlags::IsFragment as i32;
  }
  if single_node_block {
    flags |= VaporVForFlags::IsSingleNode as i32;
  }
  if once {
    flags |= VaporVForFlags::Once as i32;
  }
  if slot_root {
    flags |= VaporVForFlags::SlotRoot as i32;
  }
  if wrapped_rows {
    flags |= VaporVForFlags::WrappedRows as i32;
  }

  let gen_callback = if let Some(key_prop) = key_prop {
    let (params, res) = context.with_id(
      || {
        (
          context.gen_alias_params(value.as_ref(), key.as_ref(), index.as_ref()),
          gen_expression(key_prop, context, None, false),
        )
      },
      self_id_map,
    );

    Some(Expression::new_arrow_function_expression(
      SPAN,
      false,
      None,
      FormalParameters::boxed(
        SPAN,
        FormalParameterKind::ArrowFormalParameters,
        params,
        None,
        ast,
      ),
      None,
      (res).into(),
      ast,
    ))
  } else if flags > 0 {
    Some(Expression::new_identifier(SPAN, "void 0", ast))
  } else {
    None
  };

  statements.extend(selector_declarations);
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
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_createFor"), ast),
            ast,
          ),
          None,
          ArenaVec::from_iter_in(
            [
              Some(source_expr.into()),
              Some(block_fn.into()),
              gen_callback.map(|i| i.into()),
              if flags > 0 {
                Some(Expression::new_numeric_literal(SPAN, flags as f64, None, ast).into())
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
        )),
        false,
        ast,
      ),
      ast,
    ),
    false,
    ast,
  )));
  statements.extend(on_reset_calls);
}

fn is_single_node_block(block: &BlockIRNode) -> bool {
  let Some(child) = get_single_returned_child(block) else {
    return false;
  };
  child.template.is_some()
}

fn is_fragment_block(block: &BlockIRNode) -> bool {
  let child = get_single_returned_child(block);
  let Some(operation) = child.and_then(|child| child.operation.as_deref()) else {
    return false;
  };
  matches!(
    operation,
    // <slot/>
    OperationNode::SlotOutlet(_) |
    // <template v-for> with a single v-for child
    OperationNode::For(_) |
    // <template v-for> with a single dynamic :key child
    OperationNode::Key(_)
  ) || // <template v-for> with a single dynamic v-if child
    matches!(operation, OperationNode::If(op) if !op.once)
}

fn get_single_returned_child<'a>(block: &'a BlockIRNode) -> Option<&'a IRDynamicInfo<'a>> {
  if block.returns.len() != 1 {
    return None;
  }
  let id = block.returns[0];
  block
    .dynamic
    .children
    .iter()
    .find(|&child| child.id.is_some_and(|i| i == id))
}

fn match_patterns<'a>(
  render: &mut BlockIRNode<'a>,
  key_prop: &Option<Expression<'a>>,
  id_map: &HashMap<&'a str, Expression<'a>>,
  context: &'a CodegenContext<'a>,
) -> (Vec<IREffect<'a>>, Vec<Expression<'a>>, Vec<IREffect<'a>>) {
  let mut effect_patterns = vec![];
  let mut selector_patterns = vec![];
  let mut key_only_binding_patterns = vec![];

  if let Some(key_prop) = key_prop {
    let key_content = key_prop.span().source_text(context.source_text);
    for effect in render.effect.iter_mut() {
      let effect_ptr = effect as *mut _;
      if let Some(selector) =
        match_selector_pattern(unsafe { &*effect_ptr }, key_content, id_map, context)
      {
        effect_patterns.push(mem::take(effect));
        selector_patterns.push(selector);
      } else if !effect.operations.is_empty()
        && let Some(ast) = get_expression(unsafe { &*effect_ptr })
        && key_content.eq(ast.span().source_text(context.source_text))
      {
        key_only_binding_patterns.push(mem::take(effect));
      }
    }
  }

  (
    effect_patterns,
    selector_patterns,
    key_only_binding_patterns,
  )
}

fn match_selector_pattern<'a>(
  effect: &'a IREffect<'a>,
  key: &str,
  id_map: &HashMap<&'a str, Expression<'a>>,
  context: &'a CodegenContext<'a>,
) -> Option<Expression<'a>> {
  if effect.operations.len() != 1 {
    return None;
  }
  let expression = get_expression(effect)?;

  let mut matcheds: Vec<(Span, Span)> = vec![];

  BinaryExpressionVisitor {
    on_binary_expression: Box::new(|ast| {
      if matches!(
        ast.operator,
        BinaryOperator::Equality | BinaryOperator::StrictEquality
      ) {
        let left = &ast.left;
        let right = &ast.right;
        let left_is_key =
          key.eq(&context.source_text[left.span().start as usize..left.span().end as usize]);
        let right_is_key =
          key.eq(&context.source_text[right.span().start as usize..right.span().end as usize]);
        if left_is_key && !right_is_key && !analyze_variable_scopes(right, id_map, context) {
          matcheds.push((left.span(), right.span()));
        } else if right_is_key && !left_is_key && !analyze_variable_scopes(left, id_map, context) {
          matcheds.push((right.span(), left.span()));
        }
      }
    }),
  }
  .visit_expression(expression);

  if matcheds.len() == 1 {
    let (key, selector) = matcheds[0];

    let mut has_extra_id = false;
    WalkIdentifiers::new(
      Box::new(|id, _, _| {
        let start = id.span.start;
        if start != key.start && start != selector.start {
          has_extra_id = true
        }
      }),
      context.options,
    )
    .visit(expression);

    if !has_extra_id {
      let content = selector.span().source_text(context.source_text);
      return Some(Expression::new_identifier(
        SPAN,
        Str::from_str_in(content, context.ast),
        context.ast,
      ));
    }
  }
  None
}

fn analyze_variable_scopes<'a>(
  ast: &Expression,
  id_map: &HashMap<&'a str, Expression<'a>>,
  context: &CodegenContext<'a>,
) -> bool {
  let mut has_local = false;
  WalkIdentifiers::new(
    Box::new(|id, _, _| {
      let name = id.name.as_str();
      if !is_globally_allowed(name) && id_map.get(name).is_some() {
        has_local = true;
      }
    }),
    context.options,
  )
  .visit(&ast.clone_in(context.ast.allocator()));
  has_local
}

fn get_expression<'a>(effect: &'a IREffect<'a>) -> Option<&'a Expression<'a>> {
  let operation = effect.operations.first();
  match operation.as_ref().unwrap() {
    OperationNode::SetText(operation) => operation.values.first(),
    OperationNode::SetNodes(operation) => operation.values.first(),
    OperationNode::CreateNodes(operation) => operation.values.first(),
    OperationNode::SetHtml(operation) => Some(&operation.value),
    OperationNode::SetEvent(operation) => Some(&operation.value),
    OperationNode::SetDynamicEvents(operation) => Some(&operation.value),
    OperationNode::SetTemplateRef(operation) => Some(&operation.value),
    OperationNode::SetProp(operation) => operation.prop.values.first(),
    OperationNode::Key(operation) => Some(&operation.value),
    _ => None,
  }
}

struct BinaryExpressionVisitor<'a> {
  on_binary_expression: Box<dyn FnMut(&BinaryExpression<'a>) + 'a>,
}
impl<'a> Visit<'a> for BinaryExpressionVisitor<'a> {
  fn visit_binary_expression(&mut self, node: &BinaryExpression<'a>) {
    self.on_binary_expression.as_mut()(node)
  }
}
