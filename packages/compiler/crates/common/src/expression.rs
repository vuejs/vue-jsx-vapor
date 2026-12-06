use oxc_allocator::{Allocator, ArenaVec, CloneIn, FromIn, GetAllocator, TakeIn};
use oxc_ast::ast::{Expression, FormalParameterKind, FormalParameters, JSXAttributeValue, Str};

use std::borrow::Cow;

use oxc_ast::builder::AstBuilder;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SPAN, SourceType, Span};
use phf::phf_set;

use crate::{
  options::TransformOptions,
  text::{decode_attr_value, get_text_like_value},
};

pub fn get_constant_expression_text<'a>(
  exp: &Expression<'a>,
  options: &TransformOptions<'a>,
) -> Option<Cow<'a, str>> {
  if let Some(value) = get_text_like_value(exp) {
    Some(value)
  } else {
    let span = exp.span();
    if span == SPAN
      && let Expression::BooleanLiteral(value) = exp
    {
      return Some(Cow::Borrowed(if value.value { "true" } else { "false" }));
    }
    let content = span.source_text(&options.source_text.borrow());
    if is_literal_whitelisted(content) || is_globally_allowed(content) {
      Some(Cow::Borrowed(content))
    } else {
      None
    }
  }
}

static LITERAL_WHITELIST: [&str; 4] = ["true", "false", "null", "this"];
pub fn is_literal_whitelisted(key: &str) -> bool {
  LITERAL_WHITELIST.contains(&key)
}

static GLOBALLY_ALLOWED: phf::Set<&'static str> = phf_set! {
    "Infinity",
    "undefined",
    "NaN",
    "isFinite",
    "isNaN",
    "parseFloat",
    "parseInt",
    "decodeURI",
    "decodeURIComponent",
    "encodeURI",
    "encodeURIComponent",
    "Math",
    "Number",
    "Date",
    "Array",
    "Object",
    "Boolean",
    "String",
    "RegExp",
    "Map",
    "Set",
    "JSON",
    "Intl",
    "BigInt",
    "console",
    "Error",
    "Symbol",
};
pub fn is_globally_allowed(key: &str) -> bool {
  GLOBALLY_ALLOWED.contains(key)
}

pub fn parse_expression<'a>(
  source: &str,
  span: Span,
  allocator: &'a Allocator,
  source_type: SourceType,
) -> Option<Expression<'a>> {
  Parser::new(
    allocator,
    Str::from_in(
      if span == SPAN {
        Cow::Borrowed(source)
      } else {
        Cow::Owned(format!(
          "/*{}*/({})",
          ".".repeat(span.start as usize - 5),
          source
        ))
      }
      .as_ref(),
      allocator,
    )
    .as_str(),
    source_type,
  )
  .parse_expression()
  .ok()
}

pub fn jsx_attribute_value_to_expression<'a>(
  value: &mut JSXAttributeValue<'a>,
  ast: &AstBuilder<'a>,
) -> Option<Expression<'a>> {
  match value {
    JSXAttributeValue::Element(value) => {
      Some(Expression::JSXElement(value.clone_in(ast.allocator())))
    }
    JSXAttributeValue::Fragment(value) => {
      Some(Expression::JSXFragment(value.clone_in(ast.allocator())))
    }
    JSXAttributeValue::StringLiteral(node) => Some(Expression::new_string_literal(
      node.span,
      Str::from_cow_in(
        &decode_attr_value(node.value.as_str().unwrap_or_default()),
        ast,
      ),
      None,
      ast,
    )),
    JSXAttributeValue::ExpressionContainer(value) => value
      .expression
      .as_expression_mut()
      .map(|exp| exp.take_in(&ast.allocator())),
  }
}

/// Wrap an expression in a zero-arg arrow function so it is evaluated lazily
/// by the runtime instead of eagerly when the surrounding code runs.
pub fn gen_getter<'a>(expression: Expression<'a>, ast: &AstBuilder<'a>) -> Expression<'a> {
  let params = FormalParameters::boxed(
    SPAN,
    FormalParameterKind::ArrowFormalParameters,
    ArenaVec::new_in(ast),
    None,
    ast,
  );
  Expression::new_arrow_function_expression(SPAN, false, None, params, None, expression.into(), ast)
}
