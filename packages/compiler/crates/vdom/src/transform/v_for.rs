use napi::{Either, bindgen_prelude::Either3};
use oxc_allocator::{ArenaBox, ArenaVec, CloneIn, TakeIn};
use oxc_ast::ast::{
  ArrowFunctionBody, AssignmentOperator, AssignmentTarget, BinaryExpression, BinaryOperator,
  BindingPattern, CallExpression, Expression, FormalParameter, FormalParameterKind,
  FormalParameters, FunctionBody, IdentifierName, IfStatement, JSXAttribute, JSXAttributeValue,
  JSXChild, LogicalOperator, ObjectProperty, PropertyKey, Statement, StaticMemberExpression, Str,
  VariableDeclaration, VariableDeclarationKind, VariableDeclarator,
};

use oxc_span::{GetSpan, SPAN, Span};

use crate::{
  ast::{ConstantTypes, ForNode, NodeTypes, VNodeCall},
  transform::{
    Directives, TransformContext,
    cache_static::{cache_static_children, get_constant_type},
    stringify_static::NsContext,
    utils::inject_prop,
  },
};
use common::{error::ErrorCodes, patch_flag::PatchFlags};

/// # SAFETY
pub unsafe fn transform_v_for<'a>(
  directives: &mut Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let JSXChild::Element(node) = (unsafe { &mut *context_node }) else {
    return None;
  };
  let is_template = directives.is_template;

  let dir = directives.v_for.as_mut()?;
  let seen = &mut context.seen.borrow_mut();
  let span = dir.span;
  if seen.contains(&span.start) {
    return None;
  }
  seen.insert(span.start);

  let ForNode {
    value,
    key,
    index,
    source,
    identifiers,
  } = get_for_parse_result(dir, context)?;

  let Some(source) = source else {
    context.options.on_error.as_ref()(ErrorCodes::VForMalformedExpression.message(), span);
    return None;
  };

  let ast = context.ast;

  // bookkeeping
  *context.options.in_v_for.borrow_mut() += 1;

  let memo = if let Some(memo_prop) = directives.v_memo.as_mut()
    && let Some(value) = &mut memo_prop.value
  {
    context.jsx_attribute_value_to_expression(value)
  } else {
    None
  };
  let key_property = if let Some(key_prop) = directives.key.as_mut()
    && let Some(value) = &mut key_prop.value
    && let Some(expression) =
      context.jsx_attribute_value_to_expression(&mut value.clone_in(context.allocator))
  {
    Some(ObjectProperty::new(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, Str::new_const("key"), ast),
      expression,
      false,
      ast,
    ))
  } else {
    None
  };

  let is_stable_fragment = (get_constant_type(
    Either::B(&source),
    context,
    &mut context.codegen_map.borrow_mut(),
  ) as i32)
    > ConstantTypes::NotConstant as i32;
  let fragment_flag = if is_stable_fragment {
    PatchFlags::StableFragment
  } else if key_property.is_some() {
    PatchFlags::KeyedFragment
  } else {
    PatchFlags::UnkeyedFragment
  };

  // create the loop render function expression now, and add the
  // iterator on exit after all children have been traversed
  let mut render_exp = CallExpression::new(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_renderList"), ast),
      ast,
    ),
    None,
    ArenaVec::from_value_in(source.into(), ast),
    false,
    ast,
  );

  let node_span = node.span;
  let fragment_span = Span::new(node_span.end, node_span.start);
  *unsafe { &mut *context_node } = context.wrap_fragment(
    Expression::JSXElement(node.take_in_box(&context.allocator)),
    fragment_span,
  );
  if let Some(NodeTypes::VNodeCall(vnode_call)) =
    context.codegen_map.borrow_mut().get_mut(&fragment_span)
  {
    vnode_call.v_for = Some(identifiers);
    vnode_call.patch_flag = Some(fragment_flag as i32);
    vnode_call.disable_tracking = !is_stable_fragment;
  } else {
    context.codegen_map.borrow_mut().insert(
      fragment_span,
      NodeTypes::VNodeCall(VNodeCall {
        tag: context.options.helper("_Fragment"),
        props: None,
        children: None,
        patch_flag: Some(fragment_flag as i32),
        dynamic_props: None,
        directives: None,
        is_block: true,
        is_block_required: false,
        needs_patch: false,
        disable_tracking: !is_stable_fragment,
        is_component: true,
        v_for: Some(identifiers),
        v_if: None,
        loc: node_span,
      }),
    );
  }

  Some(Box::new(move || {
    *context.options.in_v_for.borrow_mut() -= 1;
    let codegen_map = context.codegen_map.as_ptr();
    let Some(NodeTypes::VNodeCall(fragment_codegen)) =
      unsafe { &mut *codegen_map }.get_mut(&fragment_span)
    else {
      return;
    };
    if let Some(v_for) = fragment_codegen.v_for.replace(vec![]) {
      context.options.remove_identifiers(v_for)
    }

    let mut key_exp = None;
    // Normal element v-for. Directly use the child's codegenNode
    // but mark it as a block.
    if let Some(codegen) = unsafe { &mut *codegen_map }.get_mut(&node_span) {
      if let Some(key_property) = key_property {
        key_exp = Some(key_property.value.clone_in(context.allocator));
        if is_template {
          inject_prop(codegen, key_property, context);
        }
      }
      if let NodeTypes::VNodeCall(child_block) = codegen {
        child_block.is_block = !is_stable_fragment || child_block.is_block_required;
        if !child_block.is_block && child_block.needs_patch {
          child_block.patch_flag =
            Some(child_block.patch_flag.unwrap_or(0) | PatchFlags::NeedPatch as i32);
        }
      }
    }
    if let JSXChild::Fragment(node) = unsafe { &mut *context_node } {
      cache_static_children(
        None,
        &mut node.children,
        context,
        &mut context.codegen_map.borrow_mut(),
        NsContext::default(),
      );
    }
    let child_block = unsafe { &mut *codegen_map }.remove(&node_span).unwrap();
    let child_block = match child_block {
      NodeTypes::VNodeCall(child_block) => {
        context.gen_vnode_call(child_block, unsafe { &mut *codegen_map })
      }
      NodeTypes::CacheExpression(exp) => exp,
      _ => unreachable!(),
    };

    if let Some(memo) = memo {
      render_exp.arguments.push(
        Expression::new_arrow_function_expression(
          SPAN,
          false,
          None,
          create_for_loop_params(
            value,
            key,
            index,
            Some(Expression::new_identifier(SPAN, "_cached", ast)),
            context,
          ),
          None,
          ArrowFunctionBody::FunctionBody(FunctionBody::boxed(
            SPAN,
            ArenaVec::new_in(ast),
            ArenaVec::from_array_in(
              [
                Statement::VariableDeclaration(VariableDeclaration::boxed(
                  SPAN,
                  VariableDeclarationKind::Const,
                  ArenaVec::from_value_in(
                    VariableDeclarator::new(
                      SPAN,
                      BindingPattern::new_binding_identifier(SPAN, "_memo", ast),
                      None,
                      Some(Expression::new_parenthesized_expression(SPAN, memo, ast)),
                      false,
                      ast,
                    ),
                    ast,
                  ),
                  false,
                  ast,
                )),
                Statement::IfStatement(IfStatement::boxed(
                  SPAN,
                  Expression::new_logical_expression(
                    SPAN,
                    if let Some(key_exp) = key_exp {
                      Expression::new_logical_expression(
                        SPAN,
                        Expression::new_logical_expression(
                          SPAN,
                          Expression::new_identifier(SPAN, "_cached", ast),
                          LogicalOperator::And,
                          Expression::StaticMemberExpression(StaticMemberExpression::boxed(
                            SPAN,
                            Expression::new_identifier(SPAN, "_cached", ast),
                            IdentifierName::new(SPAN, "el", ast),
                            false,
                            ast,
                          )),
                          ast,
                        ),
                        LogicalOperator::And,
                        Expression::new_binary_expression(
                          SPAN,
                          Expression::StaticMemberExpression(StaticMemberExpression::boxed(
                            SPAN,
                            Expression::new_identifier(SPAN, "_cached", ast),
                            IdentifierName::new(SPAN, "key", ast),
                            false,
                            ast,
                          )),
                          BinaryOperator::StrictEquality,
                          key_exp,
                          ast,
                        ),
                        ast,
                      )
                    } else {
                      Expression::new_identifier(SPAN, "_cached", ast)
                    },
                    LogicalOperator::And,
                    Expression::new_call_expression(
                      SPAN,
                      Expression::new_identifier(
                        SPAN,
                        Str::from_str_in(context.options.helper("_isMemoSame"), ast),
                        ast,
                      ),
                      None,
                      ArenaVec::from_array_in(
                        [
                          Expression::new_identifier(SPAN, "_cached", ast).into(),
                          Expression::new_identifier(SPAN, "_memo", ast).into(),
                        ],
                        ast,
                      ),
                      false,
                      ast,
                    ),
                    ast,
                  ),
                  Statement::new_return_statement(
                    SPAN,
                    Some(Expression::new_identifier(SPAN, "_cached", ast)),
                    ast,
                  ),
                  None,
                  ast,
                )),
                Statement::VariableDeclaration(VariableDeclaration::boxed(
                  SPAN,
                  VariableDeclarationKind::Const,
                  ArenaVec::from_value_in(
                    VariableDeclarator::new(
                      SPAN,
                      BindingPattern::new_binding_identifier(SPAN, "_item", ast),
                      None,
                      Some(child_block),
                      false,
                      ast,
                    ),
                    ast,
                  ),
                  false,
                  ast,
                )),
                Statement::new_expression_statement(
                  SPAN,
                  Expression::new_assignment_expression(
                    SPAN,
                    AssignmentOperator::Assign,
                    AssignmentTarget::StaticMemberExpression(StaticMemberExpression::boxed(
                      SPAN,
                      Expression::new_identifier(SPAN, "_item", ast),
                      IdentifierName::new(SPAN, "memo", ast),
                      false,
                      ast,
                    )),
                    Expression::new_identifier(SPAN, "_memo", ast),
                    ast,
                  ),
                  ast,
                ),
                Statement::new_return_statement(
                  SPAN,
                  Some(Expression::new_identifier(SPAN, "_item", ast)),
                  ast,
                ),
              ],
              ast,
            ),
            ast,
          )),
          ast,
        )
        .into(),
      );
      render_exp
        .arguments
        .push(Expression::new_identifier(SPAN, "_cache", ast).into());
      render_exp.arguments.push(
        Expression::new_numeric_literal(SPAN, *context.cache_index.borrow() as f64, None, ast)
          .into(),
      );
      *context.cache_index.borrow_mut() += 1;
    } else {
      render_exp.arguments.push(
        Expression::new_arrow_function_expression(
          SPAN,
          false,
          None,
          create_for_loop_params(value, key, index, None, context),
          None,
          (child_block).into(),
          ast,
        )
        .into(),
      );
    }

    fragment_codegen.children = Some(Either3::C(Expression::CallExpression(ArenaBox::new_in(
      render_exp, ast,
    ))));
  }))
}

pub fn get_for_parse_result<'a>(
  dir: &mut JSXAttribute<'a>,
  context: &'a TransformContext<'a>,
) -> Option<ForNode<'a>> {
  let mut value = None;
  let mut index = None;
  let mut key = None;
  let mut source = None;
  if let Some(dir_value) = &mut dir.value {
    let expression = if let JSXAttributeValue::ExpressionContainer(dir_value) = dir_value {
      dir_value.expression.as_expression_mut().map(|expression| {
        expression
          .without_parentheses_mut()
          .get_inner_expression_mut()
      })
    } else {
      None
    };
    if let Some(expression) = expression
      && let Expression::BinaryExpression(expression) = expression
    {
      let expression = expression as *mut oxc_allocator::Box<BinaryExpression>;
      let left = unsafe { &mut *expression }
        .left
        .without_parentheses_mut()
        .get_inner_expression_mut();
      if let Expression::SequenceExpression(left) = left {
        let expressions = &mut left.expressions as *mut oxc_allocator::Vec<Expression>;
        value = unsafe { &mut *expressions }
          .get_mut(0)
          .map(|e| e.take_in(&context.allocator));
        key = unsafe { &mut *expressions }
          .get_mut(1)
          .map(|e| e.take_in(&context.allocator));
        index = unsafe { &mut *expressions }
          .get_mut(2)
          .map(|e| e.take_in(&context.allocator));
      } else {
        value = Some(left.take_in(&context.allocator));
      };
      source = Some(
        unsafe { &mut *expression }
          .right
          .take_in(&context.allocator),
      );
    }
  } else {
    context.options.on_error.as_ref()(ErrorCodes::VForNoExpression.message(), dir.span);
    return None;
  }
  // scope management
  // inject identifiers to context
  let mut identifiers = vec![];
  identifiers.extend(context.add_identifiers(&value.as_ref()));
  identifiers.extend(context.add_identifiers(&key.as_ref()));
  identifiers.extend(context.add_identifiers(&index.as_ref()));
  Some(ForNode {
    value,
    index,
    key,
    source,
    identifiers,
  })
}

pub fn create_for_loop_params<'a>(
  value: Option<Expression<'a>>,
  key: Option<Expression<'a>>,
  index: Option<Expression<'a>>,
  memo: Option<Expression<'a>>,
  context: &TransformContext<'a>,
) -> ArenaBox<'a, FormalParameters<'a>> {
  let ast = context.ast;
  FormalParameters::boxed(
    SPAN,
    FormalParameterKind::ArrowFormalParameters,
    ArenaVec::from_iter_in(
      [
        if let Some(value) = value {
          if let Expression::Identifier(value) = value {
            Some(FormalParameter::new_plain(
              SPAN,
              BindingPattern::new_binding_identifier(value.span, value.name, ast),
              ast,
            ))
          } else {
            let span = value.span();
            Some(FormalParameter::new_plain(
              SPAN,
              BindingPattern::new_binding_identifier(
                span,
                span.source_text(context.source_text),
                ast,
              ),
              ast,
            ))
          }
        } else if key.is_some() || index.is_some() || memo.is_some() {
          Some(FormalParameter::new_plain(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, "_", ast),
            ast,
          ))
        } else {
          None
        },
        if let Some(Expression::Identifier(key)) = key {
          Some(FormalParameter::new_plain(
            SPAN,
            BindingPattern::new_binding_identifier(key.span, key.name, ast),
            ast,
          ))
        } else if index.is_some() || memo.is_some() {
          Some(FormalParameter::new_plain(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, "__", ast),
            ast,
          ))
        } else {
          None
        },
        if let Some(Expression::Identifier(index)) = index {
          Some(FormalParameter::new_plain(
            SPAN,
            BindingPattern::new_binding_identifier(index.span, index.name, ast),
            ast,
          ))
        } else if memo.is_some() {
          Some(FormalParameter::new_plain(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, "___", ast),
            ast,
          ))
        } else {
          None
        },
        if let Some(Expression::Identifier(memo)) = memo {
          Some(FormalParameter::new_plain(
            SPAN,
            BindingPattern::new_binding_identifier(memo.span, memo.name, ast),
            ast,
          ))
        } else {
          None
        },
      ]
      .into_iter()
      .flatten(),
      ast,
    ),
    None,
    ast,
  )
}
