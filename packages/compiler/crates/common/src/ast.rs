use oxc_allocator::{ArenaBox, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::{
  Expression, JSXAttributeItem, JSXAttributeName, JSXAttributeValue, JSXChild, JSXClosingElement,
  JSXClosingFragment, JSXElementName, JSXFragment, JSXOpeningElement, JSXOpeningFragment,
};
use oxc_ast::builder::AstBuilder;
use oxc_span::{GetSpan, SPAN, Span};

use crate::{options::TransformOptions, text::is_empty_text};

#[derive(Debug)]
pub struct RootNode;
impl<'a> RootNode {
  pub fn from(
    ast: &'a AstBuilder,
    options: &TransformOptions<'a>,
    expression: Expression<'a>,
    ignore_fragment: bool,
    key: Option<i32>,
  ) -> JSXChild<'a> {
    let allocator = ast.allocator();
    let mut is_fragment = false;
    let key_attribute = key.map(|key| {
      JSXAttributeItem::new_attribute(
        SPAN,
        JSXAttributeName::new_identifier(SPAN, "key", ast),
        Some(JSXAttributeValue::new_expression_container(
          SPAN,
          Expression::new_numeric_literal(SPAN, key as f64, None, ast).into(),
          ast,
        )),
        ast,
      )
    });
    let children = match expression {
      Expression::JSXFragment(mut node) => {
        is_fragment = true;
        if ignore_fragment {
          node.children.take_in(&allocator)
        } else {
          if let Some(key_attribute) = key_attribute {
            let fargment = options.helper("_Fragment");
            ArenaVec::from_value_in(
              JSXChild::new_element(
                SPAN,
                JSXOpeningElement::boxed(
                  SPAN,
                  JSXElementName::new_identifier_reference(SPAN, fargment, ast),
                  None,
                  ArenaVec::from_value_in(key_attribute, ast),
                  ast,
                ),
                node.children.take_in(&allocator),
                Some(JSXClosingElement::boxed(
                  SPAN,
                  JSXElementName::new_identifier(SPAN, fargment, ast),
                  ast,
                )),
                ast,
              ),
              ast,
            )
          } else {
            ArenaVec::from_value_in(JSXChild::Fragment(node), ast)
          }
        }
      }
      Expression::JSXElement(mut node) => {
        if let Some(key_attribute) = key_attribute
          && node
            .opening_element
            .attributes
            .iter()
            .find(|attr| attr.as_attribute().is_some_and(|attr| attr.is_key()))
            .is_none()
        {
          node.opening_element.attributes.insert(0, key_attribute);
        }
        ArenaVec::from_value_in(
          JSXChild::Element(ArenaBox::new_in(node.take_in(&allocator), ast)),
          ast,
        )
      }
      _ => ArenaVec::new_in(ast),
    };

    let mut is_single_root = false;
    if !is_fragment {
      for child in children.iter() {
        if !is_empty_text(child) {
          if is_single_root {
            is_single_root = false;
            break;
          }
          is_single_root = true;
        }
      }
    }
    let span = Span::new(
      if is_fragment {
        2
      } else if is_single_root {
        3
      } else {
        1
      },
      0,
    );
    JSXChild::Fragment(JSXFragment::boxed(
      span,
      JSXOpeningFragment::new(SPAN, ast),
      children,
      JSXClosingFragment::new(SPAN, ast),
      ast,
    ))
  }
  pub fn is_root(node: &JSXChild) -> bool {
    let span = node.span();
    if span.end == 0 {
      let offset = span.start - span.end;
      offset > 0 && offset < 4
    } else {
      false
    }
  }
  pub fn is_fragment(node: &JSXChild) -> bool {
    let span = node.span();
    if span.end == 0 {
      span.start - span.end == 2
    } else {
      false
    }
  }
  pub fn is_single_root(span: Span) -> bool {
    if span.end == 0 {
      span.start - span.end == 3
    } else {
      false
    }
  }
}

pub fn get_first_child<'a, 'b>(
  children: &'a oxc_allocator::Vec<JSXChild<'b>>,
) -> Option<&'a JSXChild<'b>> {
  let mut first_child = None;
  for child in children.iter() {
    if !is_empty_text(child) {
      if first_child.is_some() {
        first_child = None;
        break;
      }
      first_child = Some(child);
    }
  }
  first_child
}
