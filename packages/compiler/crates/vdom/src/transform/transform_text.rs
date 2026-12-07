use napi::bindgen_prelude::Either3;
use oxc_allocator::{ArenaBox, ArenaVec, TakeIn};
use oxc_ast::ast::{
  ConditionalExpression, Expression, JSXChild, ObjectProperty, ObjectPropertyKind, PropertyKey, Str,
};

use oxc_span::{GetSpan, SPAN};

use crate::{
  ast::{NodeTypes, VNodeCall},
  transform::{
    TransformContext, cache_static::cache_static_children, stringify_static::NsContext,
    utils::inject_prop,
  },
};

use common::{
  check::{get_directive_name, is_built_in_directive},
  directive::Directives,
  expression::gen_getter,
  patch_flag::PatchFlags,
  text::resolve_jsx_text,
};

/// # SAFETY
/// Merge adjacent text nodes and expressions into a single expression
/// e.g. <div>abc {{ d }} {{ e }}</div> should have a single expression node as child.
pub unsafe fn transform_text<'a>(
  directives: &Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let ast = context.ast;
  let node = unsafe { &mut *context_node };
  let is_component = directives.is_component;
  let is_template = directives.is_template;
  if !matches!(node, JSXChild::Element(_) | JSXChild::Fragment(_)) {
    return None;
  }

  Some(Box::new(move || {
    let children = match unsafe { &mut *context_node } {
      JSXChild::Element(node) => &mut node.children,
      JSXChild::Fragment(node) => &mut node.children,
      _ => unreachable!(),
    };
    let has_text = children.iter().any(|child| is_text_like(child));

    // if this is a plain element with a single text child, leave it
    // as-is since the runtime has dedicated fast path for this by directly
    // setting textContent of the element.
    // for component root it's always normalized anyway.
    if !has_text
      || (children.len() == 1
        && (if let JSXChild::Element(node) = node {
          // #3756
          // custom directives can potentially add DOM elements arbitrarily,
          // we need to avoid setting textContent of the element at runtime
          // to avoid accidentally overwriting the DOM elements added
          // by the user through custom directives.
          !is_template
            && !is_component
            && !node.opening_element.attributes.iter().any(|p| {
              p.as_attribute()
                .map(|p| {
                  !matches!(
                    get_directive_name(&p.name.get_identifier().name),
                    "on" | "bind"
                  ) && !is_built_in_directive(&p.name.get_identifier().name[2..])
                })
                .unwrap_or_default()
            })
            && if let Some(JSXChild::ExpressionContainer(child)) = children.first_mut() {
              matches!(child.expression.as_expression_mut(), Some(exp) if exp.is_literal())
            } else {
              true
            }
        } else {
          false
        }))
    {
      return;
    }

    // pre-convert text nodes into createTextVNode(text) calls to avoid
    // runtime normalization.
    for child in children.iter_mut() {
      if is_text_like(child) {
        let mut call_args = ArenaVec::new_in(ast);
        // createTextVNode defaults to single whitespace, so if it is a
        // single space the code could be an empty call to save bytes
        if let JSXChild::Text(child) = child {
          if child.value.trim().is_empty() {
            call_args.push(Expression::new_string_literal(SPAN, " ", None, ast).into())
          } else {
            call_args.push(
              Expression::new_string_literal(
                SPAN,
                Str::from_str_in(&resolve_jsx_text(child), ast),
                None,
                ast,
              )
              .into(),
            )
          }
        } else if let JSXChild::ExpressionContainer(child) = child
          && let Some(exp) = child.expression.as_expression_mut()
        {
          if let Expression::ConditionalExpression(exp) = exp {
            transform_condition_expression(exp, unsafe { &mut *context_node }, context);
            continue;
          } else if exp.is_literal() || !context.options.optimize {
            call_args.push(
              context
                .process_expression(child.expression.to_expression_mut())
                .0
                .into(),
            );
          } else {
            call_args.push(
              gen_getter(
                context
                  .process_expression(child.expression.to_expression_mut())
                  .0,
                ast,
              )
              .into(),
            )
          }
        };
        context.codegen_map.borrow_mut().insert(
          child.span(),
          NodeTypes::TextCallNode(Expression::new_call_expression(
            child.span(),
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(context.options.helper("_normalizeVNode"), ast),
              ast,
            ),
            None,
            call_args,
            false,
            ast,
          )),
        );
      }
    }
  }))
}

fn is_text_like(node: &JSXChild) -> bool {
  matches!(node, JSXChild::Text(_) | JSXChild::ExpressionContainer(_))
}

fn transform_condition_expression<'a>(
  node: &mut ConditionalExpression<'a>,
  parent: &mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) {
  node.test = context.process_expression(&mut node.test).0;
  let context_v_if_map = context.v_if_map.as_ptr();
  let v_if_map = unsafe { &mut *context_v_if_map }
    .entry(parent.span())
    .or_default();
  let key = v_if_map.0;
  v_if_map.0 += 2;
  transform_branch(&mut node.consequent, key, parent, context);
  transform_branch(&mut node.alternate, key + 1, parent, context);
}

fn transform_branch<'a>(
  exp: &mut Expression<'a>,
  key: usize,
  parent: &mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
) {
  let ast = context.ast;
  let exp = exp.without_parentheses_mut().get_inner_expression_mut();
  if exp.is_literal() || exp.evaluate_to_undefined() {
    *exp = Expression::new_call_expression(
      SPAN,
      Expression::new_identifier(
        SPAN,
        Str::from_str_in(context.options.helper("_normalizeVNode"), ast),
        ast,
      ),
      None,
      ArenaVec::from_value_in(gen_getter(exp.take_in(&context.allocator), ast).into(), ast),
      false,
      ast,
    );
    return;
  }
  let span = exp.span();
  let mut branch = if let Expression::JSXElement(branch) = exp {
    JSXChild::Element(branch.take_in_box(&context.allocator))
  } else {
    context.wrap_fragment(exp.take_in(&context.allocator), span)
  };
  unsafe {
    context.transform_node(&mut branch, Some(parent));
    let codegen_map = &mut context.codegen_map.borrow_mut();
    let key_property = ObjectProperty::new(
      SPAN,
      PropertyKey::new_static_identifier(SPAN, "key", ast),
      Expression::new_numeric_literal(SPAN, key as f64, None, ast),
      false,
      ast,
    );
    if let Some(mut codegen) = codegen_map.remove(&span) {
      let key_property = inject_prop(&mut codegen, key_property, context);
      match codegen {
        NodeTypes::VNodeCall(mut vnode_call) => {
          vnode_call.is_block = true;
          cache_static_children(
            None,
            &mut ArenaVec::from_value_in(branch, ast),
            context,
            codegen_map,
            NsContext::default(),
          );
          *exp = context.gen_vnode_call(vnode_call, codegen_map);
        }
        NodeTypes::CacheExpression(cache_exp) => {
          *exp = if let Some(key_property) = key_property {
            context.gen_vnode_call(
              VNodeCall {
                tag: context.options.helper("_Fragment"),
                props: Some(Expression::new_object_expression(
                  SPAN,
                  ArenaVec::from_value_in(
                    ObjectPropertyKind::ObjectProperty(ArenaBox::new_in(key_property, ast)),
                    ast,
                  ),
                  ast,
                )),
                children: Some(Either3::C(Expression::new_array_expression(
                  SPAN,
                  ArenaVec::from_value_in(cache_exp.into(), ast),
                  ast,
                ))),
                patch_flag: Some(PatchFlags::StableFragment as i32),
                directives: None,
                dynamic_props: None,
                is_block: true,
                is_block_required: false,
                needs_patch: false,
                disable_tracking: false,
                is_component: true,
                v_for: None,
                v_if: None,
                loc: SPAN,
              },
              codegen_map,
            )
          } else {
            cache_exp
          };
        }
        _ => {}
      }
    }
  }
}
