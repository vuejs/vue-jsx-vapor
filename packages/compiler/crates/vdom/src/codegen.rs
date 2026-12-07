use oxc_allocator::{ArenaBox, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::{
  Argument, ArrowFunctionBody, BindingPattern, Expression, FormalParameter, FormalParameterKind,
  FormalParameters, FunctionBody, JSXChild, Statement, Str, StringLiteral, VariableDeclaration,
  VariableDeclarationKind, VariableDeclarator,
};
use rustc_hash::FxHashMap as HashMap;

use common::text::{compact_hash_string, resolve_jsx_text, to_valid_asset_id};
use napi::bindgen_prelude::Either3;

use oxc_span::{GetSpan, SPAN, Span};

use crate::{
  ast::{NodeTypes, VNodeCall, VNodeCallChildren, get_vnode_block_helper, get_vnode_helper},
  transform::TransformContext,
};

impl<'a> TransformContext<'a> {
  // IR -> JS codegen
  pub fn generate(self) -> Expression<'a> {
    let ast = self.ast;
    let mut statements = ArenaVec::new_in(ast);

    if *self.cache_index.borrow() > 0 {
      statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
        SPAN,
        VariableDeclarationKind::Const,
        ArenaVec::from_value_in(
          VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, "_cache", ast),
            None,
            Some(Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_createVNodeCache"), ast),
                ast,
              ),
              None,
              ArenaVec::from_value_in(
                Expression::new_string_literal(
                  SPAN,
                  Str::from_str_in(
                    &compact_hash_string(&format!(
                      "{}{}",
                      self.options.filename,
                      self.options.cache_index.borrow(),
                    )),
                    ast,
                  ),
                  None,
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
      )));
      *self.options.cache_index.borrow_mut() += 1;
    }

    if *self.has_slot.borrow() {
      statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
        SPAN,
        VariableDeclarationKind::Const,
        ArenaVec::from_value_in(
          VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, "_slots", ast),
            None,
            Some(Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_useSlots"), ast),
                ast,
              ),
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
      )))
    }

    for name in self.components.borrow_mut().drain(..) {
      statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
        SPAN,
        VariableDeclarationKind::Const,
        ArenaVec::from_value_in(
          VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(
              SPAN,
              Str::from_str_in(&to_valid_asset_id(name, "component"), ast),
              ast,
            ),
            None,
            Some(Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_resolveComponent1"), ast),
                ast,
              ),
              None,
              ArenaVec::from_array_in(
                [Argument::StringLiteral(StringLiteral::boxed(
                  SPAN,
                  Str::from_str_in(name, ast),
                  None,
                  ast,
                ))],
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
    }

    for name in self.directives.borrow_mut().drain(..) {
      statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
        SPAN,
        VariableDeclarationKind::Const,
        ArenaVec::from_value_in(
          VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(
              SPAN,
              Str::from_str_in(&to_valid_asset_id(name, "directive"), ast),
              ast,
            ),
            None,
            Some(Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_resolveDirective"), ast),
                ast,
              ),
              None,
              ArenaVec::from_value_in(
                Argument::StringLiteral(StringLiteral::boxed(
                  SPAN,
                  Str::from_str_in(name, ast),
                  None,
                  ast,
                )),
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
      )))
    }

    if let JSXChild::Fragment(node) = &mut *self.root_node.borrow_mut()
      && let Some(child) = &node.children.first()
    {
      let codegen_map = &mut self.codegen_map.borrow_mut();
      if let Some(codegen) = codegen_map.remove(&child.span()) {
        let exp = match codegen {
          NodeTypes::VNodeCall(vnode_call) => self.gen_vnode_call(vnode_call, codegen_map),
          NodeTypes::TextCallNode(exp) => exp,
          NodeTypes::CacheExpression(exp) => exp,
        };
        if statements.is_empty() && self.root_assign_name.is_none() {
          return exp;
        }
        statements.push(Statement::new_return_statement(SPAN, Some(exp), ast))
      }
    }

    Expression::new_call_expression(
      SPAN,
      Expression::new_parenthesized_expression(
        SPAN,
        Expression::new_arrow_function_expression(
          SPAN,
          false,
          None,
          FormalParameters::boxed(
            SPAN,
            FormalParameterKind::ArrowFormalParameters,
            if let Some(root_assign_name) = self.root_assign_name {
              ArenaVec::from_value_in(
                FormalParameter::new_plain(
                  SPAN,
                  BindingPattern::new_binding_identifier(SPAN, root_assign_name, ast),
                  ast,
                ),
                ast,
              )
            } else {
              ArenaVec::new_in(ast)
            },
            None,
            ast,
          ),
          None,
          ArrowFunctionBody::FunctionBody(FunctionBody::boxed(
            SPAN,
            ArenaVec::new_in(ast),
            statements,
            ast,
          )),
          ast,
        ),
        ast,
      ),
      None,
      if let Some(root_assign_name) = self.root_assign_name {
        ArenaVec::from_value_in(
          Expression::new_identifier(SPAN, root_assign_name, ast).into(),
          ast,
        )
      } else {
        ArenaVec::new_in(ast)
      },
      false,
      ast,
    )
  }

  pub fn gen_node_list(
    &self,
    children: VNodeCallChildren<'a>,
    codegen_map: &mut HashMap<Span, NodeTypes<'a>>,
  ) -> Expression<'a> {
    let ast = self.ast;

    match children {
      Either3::A(children) => self
        .gen_node(
          unsafe { &mut *children }.take_in(&ast.allocator()),
          codegen_map,
        )
        .unwrap(),
      Either3::B(children) => Expression::new_array_expression(
        SPAN,
        ArenaVec::from_iter_in(
          unsafe { &mut *children }.into_iter().filter_map(|child| {
            self
              .gen_node(child.take_in(&self.allocator), codegen_map)
              .map(|node| node.into())
          }),
          ast,
        ),
        ast,
      ),
      Either3::C(children) => children,
    }
  }

  pub fn gen_node(
    &self,
    node: JSXChild<'a>,
    codegen_map: &mut HashMap<Span, NodeTypes<'a>>,
  ) -> Option<Expression<'a>> {
    let ast = self.ast;
    if let Some(codegen) = codegen_map.remove(&node.span()) {
      Some(match codegen {
        NodeTypes::VNodeCall(codegen) => self.gen_vnode_call(codegen, codegen_map),
        NodeTypes::TextCallNode(codegen) => codegen,
        NodeTypes::CacheExpression(codegen) => codegen,
      })
    } else {
      match node {
        JSXChild::Text(node) => Some(Expression::new_string_literal(
          node.span,
          Str::from_str_in(&resolve_jsx_text(&node), ast),
          None,
          ast,
        )),
        JSXChild::ExpressionContainer(mut node) => {
          Some(node.expression.to_expression_mut().take_in(&self.allocator))
        }
        _ => None,
      }
    }
  }

  pub fn gen_vnode_call(
    &self,
    node: VNodeCall<'a>,
    codegen_map: &mut HashMap<Span, NodeTypes<'a>>,
  ) -> Expression<'a> {
    let ast = self.ast;
    let VNodeCall {
      tag,
      props,
      children,
      mut patch_flag,
      dynamic_props,
      directives,
      is_block,
      disable_tracking,
      is_component,
      v_for,
      ..
    } = node;

    if !self.options.optimize {
      patch_flag = None;
    }

    // skip v-if / else-if generated fragment
    if tag.is_empty()
      && let Some(children) = children
    {
      return self.gen_node_list(children, codegen_map);
    }

    let call_helper = if is_block && self.options.optimize {
      get_vnode_block_helper(
        self.options.ssr,
        if v_for.is_some() || ["Fragment", "_Fragment"].contains(&tag) {
          false
        } else {
          is_component
        },
      )
    } else {
      get_vnode_helper(
        self.options.ssr,
        if !self.options.optimize {
          true
        } else {
          is_component
        },
      )
    };
    let mut result = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(self.options.helper(call_helper), ast),
        ast,
      ),
      None,
      ArenaVec::from_iter_in(
        [
          Some(
            if is_component {
              Expression::new_identifier(SPAN, Str::from_str_in(tag, ast), ast)
            } else {
              Expression::new_string_literal(SPAN, Str::from_str_in(tag, ast), None, ast)
            }
            .into(),
          ),
          if let Some(props) = props {
            Some(props.into())
          } else if children.is_some() || patch_flag.is_some() || dynamic_props.is_some() {
            Some(Expression::new_null_literal(SPAN, ast).into())
          } else {
            None
          },
          if let Some(children) = children {
            Some(self.gen_node_list(children, codegen_map).into())
          } else if patch_flag.is_some() || dynamic_props.is_some() {
            Some(Expression::new_null_literal(SPAN, ast).into())
          } else {
            None
          },
          if let Some(patch_flag) = patch_flag {
            Some(Expression::new_numeric_literal(SPAN, patch_flag as f64, None, ast).into())
          } else if dynamic_props.is_some() {
            Some(Expression::new_null_literal(SPAN, ast).into())
          } else {
            None
          },
          dynamic_props.map(|dynamic_props| dynamic_props.into()),
        ]
        .into_iter()
        .flatten(),
        ast,
      ),
      false,
      ast,
    );
    if is_block && self.options.optimize {
      result = Expression::new_parenthesized_expression(
        SPAN,
        Expression::new_sequence_expression(
          SPAN,
          ArenaVec::from_array_in(
            [
              Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(
                  SPAN,
                  Str::from_str_in(self.options.helper("_openBlock"), ast),
                  ast,
                ),
                None,
                if disable_tracking {
                  ArenaVec::from_value_in(
                    Expression::new_boolean_literal(SPAN, true, ast).into(),
                    ast,
                  )
                } else {
                  ArenaVec::new_in(ast)
                },
                false,
                ast,
              ),
              result,
            ],
            ast,
          ),
          ast,
        ),
        ast,
      )
    }

    if let Some(directives) = directives {
      result = Expression::new_call_expression(
        SPAN,
        Expression::new_identifier(
          SPAN,
          Str::from_str_in(self.options.helper("_withDirectives"), ast),
          ast,
        ),
        None,
        ArenaVec::from_array_in(
          [
            result.into(),
            Argument::ArrayExpression(ArenaBox::new_in(directives, ast)),
          ],
          ast,
        ),
        false,
        ast,
      )
    }

    result
  }
}
