pub mod block;
pub mod component;
pub mod destructure;
pub mod directive;
pub mod dom;
pub mod event;
pub mod expression;
pub mod html;
pub mod key;
pub mod operation;
pub mod prop;
pub mod slot;
pub mod slot_outlet;
pub mod template;
pub mod template_ref;
pub mod text;
pub mod v_for;
pub mod v_if;
pub mod v_model;
pub mod v_show;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  Argument, ArrowFunctionBody, BindingPattern, Expression, FormalParameterKind, FormalParameters,
  FunctionBody, Statement, Str, StringLiteral, VariableDeclaration, VariableDeclarationKind,
  VariableDeclarator,
};
use rustc_hash::FxHashMap as HashMap;
use std::{cell::RefCell, mem};

use common::{options::TransformOptions, text::to_valid_asset_id};
use oxc_ast::builder::AstBuilder;
use oxc_span::SPAN;

use crate::{
  generate::block::gen_block_content,
  ir::index::{BlockIRNode, RootIRNode},
  transform::TransformContext,
};

pub struct CodegenContext<'a> {
  pub source_text: &'a str,
  pub options: &'a TransformOptions<'a>,
  pub identifiers: &'a RefCell<HashMap<&'a str, Vec<Option<Expression<'a>>>>>,
  pub ir: RootIRNode<'a>,
  pub block: RefCell<BlockIRNode<'a>>,
  pub scope_level: RefCell<i32>,
  pub in_slot_block: RefCell<bool>,
  pub ast: &'a AstBuilder<'a>,
  slot_index: RefCell<usize>,
}

impl<'a> CodegenContext<'a> {
  pub fn new(context: TransformContext<'a>) -> CodegenContext<'a> {
    let ir = context.ir.take();
    let block = context.block.take();
    *context.options.in_v_for.borrow_mut() = *context.in_v_for.borrow();
    *context.options.in_v_once.borrow_mut() = *context.in_v_once.borrow();
    CodegenContext {
      source_text: context.source_text,
      options: context.options,
      identifiers: &context.options.vapor_identifiers,
      block: RefCell::new(block),
      scope_level: RefCell::new(0),
      in_slot_block: RefCell::new(false),
      ir,
      ast: context.ast,
      slot_index: RefCell::new(0),
    }
  }

  pub fn with_id<T, V: Into<Option<Expression<'a>>>>(
    &self,
    _fn: impl FnOnce() -> T,
    id_map: HashMap<&'a str, V>,
  ) -> T {
    let ids = id_map.keys().copied().collect::<Vec<_>>();
    for (id, value) in id_map {
      self.push_identifier(id, value.into());
    }

    let ret = _fn();

    for id in ids {
      self.pop_identifier(id);
    }

    ret
  }

  pub(crate) fn push_identifier(&self, id: &'a str, value: Option<Expression<'a>>) {
    self
      .identifiers
      .borrow_mut()
      .entry(id)
      .or_default()
      .push(value);
  }

  pub(crate) fn pop_identifier(&self, id: &'a str) -> Option<Option<Expression<'a>>> {
    self.identifiers.borrow_mut().get_mut(id)?.pop()
  }

  pub fn enter_slot_block(&self) -> impl FnOnce() {
    let parent = *self.in_slot_block.borrow();
    *self.in_slot_block.borrow_mut() = true;
    move || *self.in_slot_block.borrow_mut() = parent
  }

  pub fn enter_block(
    &self,
    block: BlockIRNode<'a>,
    context_block: &mut BlockIRNode<'a>,
  ) -> impl FnOnce() {
    let parent = mem::take(context_block);
    *context_block = block;
    || *context_block = parent
  }

  pub fn enter_scope(&self) -> (i32, impl FnOnce()) {
    let mut scope_level = self.scope_level.borrow_mut();
    let current = *scope_level;
    *scope_level += 1;
    (current, || *self.scope_level.borrow_mut() -= 1)
  }

  // a slot block emitted after the block that contains it would reuse the
  // level of its enclosing slot and shadow its props
  pub fn next_slot_props_index(&self) -> i32 {
    let mut index = self.options.vapor_slot_props_index.borrow_mut();
    let current = *index;
    *index += 1;
    current
  }

  // IR -> JS codegen
  pub fn generate(self: CodegenContext<'a>) -> Expression<'a> {
    let ast = self.ast;
    let mut statements = ArenaVec::new_in(ast);

    if self.ir.has_template_ref {
      statements.push(Statement::VariableDeclaration(VariableDeclaration::boxed(
        SPAN,
        VariableDeclarationKind::Const,
        ArenaVec::from_value_in(
          VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, "_setTemplateRef", ast),
            None,
            Some(Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(self.options.helper("_createTemplateRefSetter"), ast),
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
      )));
    }

    for name in &self.ir.components {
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
                Str::from_str_in(self.options.helper("_resolveComponent"), ast),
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

    for name in &self.ir.directives {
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

    let context_block = &mut *self.block.borrow_mut() as *mut BlockIRNode;
    statements.extend(gen_block_content(
      None,
      unsafe { &*(&self as *const _) },
      unsafe { &mut *context_block },
      None,
    ));

    if !self.options.delegates.borrow().is_empty() {
      self.options.helper("_delegateEvents");
    }
    if !&self.options.templates.borrow().entries.is_empty() {
      self.options.helper("_template");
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
            ArenaVec::new_in(ast),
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
      ArenaVec::new_in(ast),
      false,
      ast,
    )
  }
}
