use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Expression, JSXChild, Str};

use oxc_span::SPAN;

use crate::{ast::NodeTypes, transform::TransformContext};
use common::directive::Directives;
use common::expression::gen_getter;

/// # SAFETY
pub unsafe fn transform_v_memo<'a>(
  directives: &mut Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let node = unsafe { &mut *context_node };
  if let JSXChild::Element(node) = node
    && directives.v_for.is_none()
    && let Some(dir) = directives.v_memo.as_mut()
  {
    let seen = &mut context.seen.borrow_mut();
    if seen.contains(&dir.span.start) || *context.options.in_v_once.borrow() || context.options.ssr
    {
      return None;
    }
    seen.insert(dir.span.start);
    let mut value = dir.value.take()?;
    let memo = context.jsx_attribute_value_to_expression(&mut value)?;
    let is_component = directives.is_component;
    return Some(Box::new(move || {
      let codegen_map = &mut context.codegen_map.borrow_mut();
      if let Some(NodeTypes::VNodeCall(mut codegen)) = codegen_map.remove(&node.span) {
        // non-component sub tree should be turned into a block
        if !is_component {
          codegen.is_block = true;
        }
        let ast = context.ast;
        let codegen = NodeTypes::CacheExpression(Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_withMemo"), ast),
            ast,
          ),
          None,
          ArenaVec::from_array_in(
            [
              memo.into(),
              gen_getter(context.gen_vnode_call(codegen, codegen_map), ast).into(),
              Expression::new_identifier(SPAN, "_cache", ast).into(),
              Expression::new_numeric_literal(
                SPAN,
                *context.cache_index.borrow() as f64,
                None,
                ast,
              )
              .into(),
            ],
            ast,
          ),
          false,
          ast,
        ));
        *context.cache_index.borrow_mut() += 1;
        codegen_map.insert(node.span, codegen);
      }
    }));
  }
  None
}
