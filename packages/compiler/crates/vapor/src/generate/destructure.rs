use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, Vec};
use oxc_ast::ast::{
  Argument, AssignmentOperator, AssignmentTarget, AssignmentTargetProperty, BindingPattern,
  Expression, FormalParameter, IdentifierName, MemberExpression, NumericLiteral,
  ObjectPropertyKind, PropertyKey, Str,
};
use rustc_hash::FxHashMap as HashMap;
use std::{cell::RefCell, rc::Rc};

use common::{expression::gen_getter, walk::WalkIdentifiers};

use oxc_ast::AstKind;
use oxc_span::{GetSpan, SPAN};

use crate::generate::{CodegenContext, expression::gen_expression};

/// Whether `id` is a name bound by the pattern, rather than one it merely
/// references (a default value, a computed key, a member expression).
fn is_binding_pattern_id<'a>(
  id: &oxc_ast::ast::IdentifierReference<'a>,
  stack: &[AstKind<'a>],
) -> bool {
  match stack.last() {
    None => true,
    Some(AstKind::AssignmentExpression(parent)) => parent.left.span().eq(&id.span),
    Some(AstKind::ObjectProperty(parent)) => parent.value.span().eq(&id.span),
    Some(AstKind::ArrayExpression(_)) => true,
    Some(AstKind::SpreadElement(_)) => true,
    // a pattern on the left of `=`: oxc keeps the ids inside it as references,
    // but they are only reached through `visit_identifier_reference`
    Some(AstKind::AssignmentTargetPropertyIdentifier(parent)) => parent.binding.span().eq(&id.span),
    Some(AstKind::ArrayAssignmentTarget(_)) => true,
    Some(AstKind::AssignmentTargetWithDefault(_)) => true,
    Some(AstKind::AssignmentTargetRest(_)) => true,
    _ => false,
  }
}

impl<'a> CodegenContext<'a> {
  /// The parameter list of a `v-for` callback (`:key`), rebuilt from the loop
  /// aliases so anything they reference (a default value, a computed key) is
  /// resolved like a normal expression.
  pub fn gen_alias_params(
    &'a self,
    value: Option<&Expression<'a>>,
    key: Option<&Expression<'a>>,
    index: Option<&Expression<'a>>,
  ) -> Vec<'a, FormalParameter<'a>> {
    let ast = self.ast;
    let mut params = ArenaVec::new_in(ast);
    if let Some(value) = value {
      params.push(FormalParameter::new_plain(
        SPAN,
        self.alias_binding_pattern(value),
        ast,
      ));
    } else if key.is_some() || index.is_some() {
      params.push(FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(SPAN, "_", ast),
        ast,
      ));
    }
    if let Some(key) = key {
      params.push(FormalParameter::new_plain(
        SPAN,
        self.alias_binding_pattern(key),
        ast,
      ));
    } else if index.is_some() {
      params.push(FormalParameter::new_plain(
        SPAN,
        BindingPattern::new_binding_identifier(SPAN, "__", ast),
        ast,
      ));
    }
    if let Some(index) = index {
      params.push(FormalParameter::new_plain(
        SPAN,
        self.alias_binding_pattern(index),
        ast,
      ));
    }
    params
  }

  /// Aliases are parsed as expressions, so an alias carrying a default value has
  /// to be rebuilt before it can be printed as a parameter; any other pattern is
  /// printed from source, which leaves its formatting alone.
  fn alias_binding_pattern(&'a self, alias: &Expression<'a>) -> BindingPattern<'a> {
    if let Expression::AssignmentExpression(assignment) = alias
      && assignment.operator == AssignmentOperator::Assign
      && let AssignmentTarget::AssignmentTargetIdentifier(id) = &assignment.left
    {
      return BindingPattern::new_assignment_pattern(
        assignment.span,
        BindingPattern::new_binding_identifier(
          id.span,
          Str::from_str_in(&id.name, self.ast),
          self.ast,
        ),
        gen_expression(
          assignment.right.clone_in(self.ast.allocator()),
          self,
          None,
          false,
        ),
        self.ast,
      );
    }
    let span = alias.span();
    BindingPattern::new_binding_identifier(
      span,
      Str::from_str_in(span.source_text(self.source_text), self.ast),
      self.ast,
    )
  }

  // construct a id -> accessor path map.
  // e.g. `{ x: { y: [z] }}` -> `Map{ 'z' => '.x.y[0]' }`
  pub fn parse_value_destructure(
    &'a self,
    value_ast: Option<&mut Expression<'a>>,
    path: Expression<'a>,
  ) -> HashMap<&'a str, Expression<'a>> {
    let id_map: Rc<RefCell<HashMap<&'a str, Expression>>> =
      Rc::new(RefCell::new(HashMap::default()));
    let Some(value_ast) = value_ast else {
      return id_map.take();
    };

    let ast = self.ast;
    let id_map_clone = id_map.clone();
    WalkIdentifiers::new(
      Box::new(move |id, _, parent_stack| {
        // the walk also reports identifiers an alias references (a default
        // value, a computed key) - only the ones it binds belong in the map.
        if !is_binding_pattern_id(id, parent_stack) {
          return;
        }
        let mut path = path.clone_in(ast.allocator());
        for i in 0..parent_stack.len() {
          let parent = parent_stack[i];
          let child = parent_stack.get(i + 1);
          let child_is_spread = if let Some(child) = child {
            matches!(
              child,
              AstKind::SpreadElement(_) | AstKind::AssignmentTargetRest(_)
            )
          } else {
            false
          };

          if let AstKind::ObjectProperty(parent) = parent {
            if let PropertyKey::StaticStringLiteral(key) = &parent.key {
              path = MemberExpression::new_computed_member_expression(
                SPAN,
                path,
                Expression::new_string_literal(SPAN, key.value, None, ast),
                false,
                ast,
              )
              .into();
            } else if parent.key.is_computed()
              && let Some(key) = parent.key.as_expression()
            {
              let key = key.clone_in(ast.allocator());
              path = MemberExpression::new_computed_member_expression(SPAN, path, key, false, ast)
                .into();
            } else if let PropertyKey::StaticIdentifier(key) = &parent.key {
              // non-computed, can only be identifier
              path = MemberExpression::new_static_member_expression(
                SPAN,
                path,
                IdentifierName::new(SPAN, key.name, ast),
                false,
                ast,
              )
              .into()
            }
          } else if let AstKind::ArrayExpression(parent) = &parent {
            let index = parent
              .elements
              .iter()
              .position(|element| {
                if let Some(child) = child {
                  element.span().eq(&child.span())
                } else {
                  element.span().eq(&id.span())
                }
              })
              .unwrap();
            if child_is_spread {
              path = Expression::new_call_expression(
                SPAN,
                MemberExpression::new_static_member_expression(
                  SPAN,
                  path,
                  IdentifierName::new(SPAN, "slice", ast),
                  false,
                  ast,
                )
                .into(),
                None,
                ArenaVec::from_value_in(
                  Argument::NumericLiteral(NumericLiteral::boxed(SPAN, index as f64, None, ast)),
                  ast,
                ),
                false,
                ast,
              );
            } else {
              path = MemberExpression::new_computed_member_expression(
                SPAN,
                path,
                Expression::new_numeric_literal(SPAN, index as f64, None, ast),
                false,
                ast,
              )
              .into();
            }
          } else if let AstKind::ObjectExpression(parent) = &parent
            && child_is_spread
          {
            let properties = &parent.properties;
            path = Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_getRestElement"), ast),
                ast,
              ),
              None,
              ArenaVec::from_array_in(
                [
                  path.into(),
                  Expression::new_array_expression(
                    SPAN,
                    ArenaVec::from_iter_in(
                      properties.iter().filter_map(|p| {
                        if let ObjectPropertyKind::ObjectProperty(p) = p {
                          Some(if let PropertyKey::StaticStringLiteral(key) = &p.key {
                            Expression::new_string_literal(SPAN, key.value, None, ast).into()
                          } else if let Some(key) = p.key.as_expression() {
                            key.clone_in(ast.allocator()).into()
                          } else {
                            let name = p
                              .key
                              .name()
                              .and_then(|name| name.into_cow_str())
                              .unwrap_or_default();
                            Expression::new_string_literal(
                              SPAN,
                              Str::from_str_in(name.as_ref(), ast),
                              None,
                              ast,
                            )
                            .into()
                          })
                        } else {
                          None
                        }
                      }),
                      ast,
                    ),
                    ast,
                  )
                  .into(),
                ],
                ast,
              ),
              false,
              ast,
            );
          } else if let AstKind::ObjectAssignmentTarget(parent) = &parent {
            // the pattern side of an assignment target; its ids reach the walk
            // only through `visit_identifier_reference`
            if child_is_spread {
              let properties = &parent.properties;
              path = Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(
                  SPAN,
                  Str::from_str_in(self.options.helper("_getRestElement"), ast),
                  ast,
                ),
                None,
                ArenaVec::from_array_in(
                  [
                    path.into(),
                    Expression::new_array_expression(
                      SPAN,
                      ArenaVec::from_iter_in(
                        properties.iter().map(|p| {
                          match p {
                            AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                              if let PropertyKey::StaticStringLiteral(key) = &p.name {
                                Expression::new_string_literal(SPAN, key.value, None, ast).into()
                              } else if let Some(key) = p.name.as_expression() {
                                key.clone_in(ast.allocator()).into()
                              } else {
                                let name = p
                                  .name
                                  .name()
                                  .and_then(|name| name.into_cow_str())
                                  .unwrap_or_default();
                                Expression::new_string_literal(
                                  SPAN,
                                  Str::from_str_in(name.as_ref(), ast),
                                  None,
                                  ast,
                                )
                                .into()
                              }
                            }
                            // `{ c, ...r }`: a shorthand property binds its own name
                            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                              Expression::new_string_literal(SPAN, p.binding.name, None, ast).into()
                            }
                          }
                        }),
                        ast,
                      ),
                      ast,
                    )
                    .into(),
                  ],
                  ast,
                ),
                false,
                ast,
              );
            } else if let Some(AstKind::AssignmentTargetPropertyProperty(prop)) = child {
              if let PropertyKey::StaticStringLiteral(key) = &prop.name {
                path = MemberExpression::new_computed_member_expression(
                  SPAN,
                  path,
                  Expression::new_string_literal(SPAN, key.value, None, ast),
                  false,
                  ast,
                )
                .into();
              } else if let Some(key) = prop.name.as_expression() {
                let key = key.clone_in(ast.allocator());
                path =
                  MemberExpression::new_computed_member_expression(SPAN, path, key, false, ast)
                    .into();
              } else if let PropertyKey::StaticIdentifier(key) = &prop.name {
                path = MemberExpression::new_static_member_expression(
                  SPAN,
                  path,
                  IdentifierName::new(SPAN, key.name, ast),
                  false,
                  ast,
                )
                .into()
              }
            } else if let Some(AstKind::AssignmentTargetPropertyIdentifier(prop)) = child {
              path = MemberExpression::new_static_member_expression(
                SPAN,
                path,
                IdentifierName::new(SPAN, prop.binding.name, ast),
                false,
                ast,
              )
              .into()
            }
          } else if let AstKind::ArrayAssignmentTarget(parent) = &parent {
            let index = parent
              .elements
              .iter()
              .position(|element| {
                if let Some(child) = child {
                  element
                    .as_ref()
                    .map(|e| e.span().eq(&child.span()))
                    .unwrap_or(false)
                } else {
                  element
                    .as_ref()
                    .map(|e| e.span().eq(&id.span))
                    .unwrap_or(false)
                }
              })
              .unwrap();
            if child_is_spread {
              path = Expression::new_call_expression(
                SPAN,
                MemberExpression::new_static_member_expression(
                  SPAN,
                  path,
                  IdentifierName::new(SPAN, "slice", ast),
                  false,
                  ast,
                )
                .into(),
                None,
                ArenaVec::from_value_in(
                  Argument::NumericLiteral(NumericLiteral::boxed(SPAN, index as f64, None, ast)),
                  ast,
                ),
                false,
                ast,
              );
            } else {
              path = MemberExpression::new_computed_member_expression(
                SPAN,
                path,
                Expression::new_numeric_literal(SPAN, index as f64, None, ast),
                false,
                ast,
              )
              .into();
            }
          } else if let AstKind::AssignmentTargetWithDefault(parent) = &parent {
            // `[x = 2]`: the default applies where it was written
            path = Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_getDefaultValue"), ast),
                ast,
              ),
              None,
              ArenaVec::from_array_in(
                [
                  path.into(),
                  gen_getter(parent.init.clone_in(ast.allocator()), ast).into(),
                ],
                ast,
              ),
              false,
              ast,
            );
          } else if let AstKind::AssignmentExpression(parent) = &parent
            && (parent.left.span().eq(&id.span)
              || matches!(
                child,
                Some(AstKind::ObjectAssignmentTarget(_) | AstKind::ArrayAssignmentTarget(_))
              ))
          {
            // default value, either inside a pattern (`[a = 1]`) or on the alias
            // itself (`(item, index = 0)`, `({ a } = {})`) - both parse as
            // assignment expressions here, as aliases are parsed as expressions.
            // Applied where it is written, so a default on an outer level wraps
            // only the accessor built so far.
            path = Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_getDefaultValue"), ast),
                ast,
              ),
              None,
              ArenaVec::from_array_in(
                [
                  path.into(),
                  gen_getter(parent.right.clone_in(ast.allocator()), ast).into(),
                ],
                ast,
              ),
              false,
              ast,
            );
          }
        }
        id_map_clone
          .borrow_mut()
          .insert(id.span().source_text(self.source_text), path);
      }),
      self.options,
    )
    .visit(value_ast);
    id_map.take()
  }
}
