use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  Argument, ArrayExpression, ArrayExpressionElement, Expression, IdentifierReference,
  ObjectExpression, ObjectPropertyKind, PropertyKey, Statement, Str,
};
use oxc_ast::builder::AstBuilder;

use oxc_span::SPAN;

use indexmap::IndexMap;

use crate::generate::CodegenContext;
use crate::generate::expression::gen_expression;
use crate::generate::v_model::gen_v_model;
use crate::generate::v_show::gen_v_show;
use crate::ir::index::DirectiveIRNode;
use common::check::is_simple_identifier;
use common::expression::gen_getter;
use common::text::to_valid_asset_id;

/**
 * Run a helper call inside the once ambient: a helper that creates its own
 * effects at a v-once site has them run once like compiled ones do.
 */
fn gen_once<'a>(call: Expression<'a>, context: &'a CodegenContext<'a>) -> Expression<'a> {
  let ast = context.ast;
  Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_withOnce"), ast),
      ast,
    ),
    None,
    ArenaVec::from_value_in(gen_getter(call, ast).into(), ast),
    false,
    ast,
  )
}

pub fn gen_builtin_directive<'a>(
  oper: DirectiveIRNode<'a>,
  context: &'a CodegenContext<'a>,
) -> Option<Statement<'a>> {
  let ast = context.ast;
  let once = oper.once;
  let call = if oper.name.as_ref() == "show" {
    gen_v_show(oper, context)
  } else if oper.name.as_ref() == "model" {
    gen_v_model(oper, context)
  } else {
    return None;
  };
  Some(Statement::new_expression_statement(
    SPAN,
    if once { gen_once(call, context) } else { call },
    ast,
  ))
}

/**
 * user directives via `withVaporDirectives`, emitted at the end of the block
 * so the element's props, children and v-model are in place first
 */
pub fn gen_custom_directives<'a>(
  by_element: IndexMap<i32, Vec<DirectiveIRNode<'a>>>,
  context: &'a CodegenContext<'a>,
) -> Vec<Statement<'a>> {
  by_element
    .into_values()
    .map(|dirs| gen_element_directives(dirs, context))
    .collect()
}

fn gen_element_directives<'a>(
  mut opers: Vec<DirectiveIRNode<'a>>,
  context: &'a CodegenContext<'a>,
) -> Statement<'a> {
  let ast = context.ast;
  let element = opers[0].element;
  // All directives on the same element share the same once ambient; the first
  // one mirrors upstream's `opers[0].once`.
  let once = opers[0].once;
  let mut directive_items = ArenaVec::new_in(ast);
  for item in &mut opers {
    let name = &item.name;
    let asset = item.asset;
    let directive_var = IdentifierReference::boxed(
      SPAN,
      if asset {
        Str::from_str_in(&to_valid_asset_id(name, "directive"), ast)
      } else {
        Str::from_str_in(name, ast)
      },
      ast,
    );
    let value = if let Some(exp) = item.dir.exp.take() {
      let expression = gen_expression(exp, context, None, false);
      Some(gen_getter(expression, ast))
    } else {
      None
    };
    let argument = item
      .dir
      .arg
      .take()
      .map(|arg| gen_getter(gen_expression(arg, context, None, false), ast));
    let modifiers = if !item.dir.modifiers.is_empty() {
      Some(gen_directive_modifiers(item.dir.modifiers.clone(), ast))
    } else {
      None
    };

    directive_items.push(ArrayExpressionElement::ArrayExpression(
      ArrayExpression::boxed(
        SPAN,
        ArenaVec::from_iter_in(
          [
            Some(ArrayExpressionElement::Identifier(directive_var)),
            if let Some(value) = value {
              Some(value.into())
            } else if argument.is_some() || modifiers.is_some() {
              Some(ArrayExpressionElement::Identifier(
                IdentifierReference::boxed(SPAN, "void 0", ast),
              ))
            } else {
              None
            },
            if let Some(argument) = argument {
              Some(argument.into())
            } else if modifiers.is_some() {
              Some(ArrayExpressionElement::Identifier(
                IdentifierReference::boxed(SPAN, "void 0", ast),
              ))
            } else {
              None
            },
            modifiers.map(ArrayExpressionElement::ObjectExpression),
          ]
          .into_iter()
          .flatten(),
          ast,
        ),
        ast,
      ),
    ));
  }
  let directives = ArrayExpression::boxed(SPAN, directive_items, ast);
  let call = Expression::new_call_expression(
    SPAN,
    Expression::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_withVaporDirectives"), ast),
      ast,
    ),
    None,
    ArenaVec::from_array_in(
      [
        Argument::Identifier(IdentifierReference::boxed(
          SPAN,
          Str::from_str_in(&format!("_n{}", element), ast),
          ast,
        )),
        Argument::ArrayExpression(directives),
      ],
      ast,
    ),
    false,
    ast,
  );
  let expression = if once { gen_once(call, context) } else { call };
  Statement::new_expression_statement(SPAN, expression, ast)
}

pub fn gen_directive_modifiers<'a>(
  modifiers: Vec<String>,
  ast: &AstBuilder<'a>,
) -> oxc_allocator::Box<'a, ObjectExpression<'a>> {
  ObjectExpression::boxed(
    SPAN,
    ArenaVec::from_iter_in(
      modifiers.into_iter().map(|modifier| {
        let modifier = if is_simple_identifier(&modifier) {
          &modifier
        } else {
          &format!("\"{}\"", modifier)
        };
        ObjectPropertyKind::new_object_property(
          SPAN,
          PropertyKey::new_static_identifier(SPAN, Str::from_str_in(modifier, ast), ast),
          Expression::new_boolean_literal(SPAN, true, ast),
          false,
          ast,
        )
      }),
      ast,
    ),
    ast,
  )
}
