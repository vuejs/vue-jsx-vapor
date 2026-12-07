use oxc_ast::ast::{ConditionalExpression, Expression, JSXChild, Str};
use rustc_hash::FxHashSet as HashSet;
use std::borrow::Cow;

use napi::Either;
use oxc_allocator::{GetAllocator, TakeIn};

use oxc_span::{GetSpan, SPAN};

use crate::{
  ir::index::{
    BlockIRNode, CreateNodesIRNode, DynamicFlag, GetTextChildIRNode, IfIRNode, OperationNode,
    SetNodesIRNode,
  },
  transform::{TransformContext, v_if::encode_if_block_shape},
};

use common::{
  ast::RootNode,
  check::is_constant_node,
  directive::Directives,
  html_nesting::is_foster_parenting_tag,
  patch_flag::VaporBlockShape,
  text::{escape_html, get_text_like_value, is_empty_text, is_text_like, resolve_jsx_text},
};

/// # SAFETY
pub unsafe fn transform_text<'a>(
  directives: &Directives,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  parent_node: &'a mut JSXChild<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let node = unsafe { &mut *context_node };
  let dynamic = &mut context_block.dynamic;
  let span = node.span();
  let seen = &mut context.seen.borrow_mut();
  if seen.contains(&span.start) {
    dynamic.flags |= DynamicFlag::NonTemplate as i32;
    return None;
  }

  match node {
    JSXChild::Element(node) if !directives.is_component => {
      let children = &mut node.children.iter_mut().collect() as *mut _;
      process_children(
        directives.is_template,
        unsafe { &mut *children },
        context,
        context_block,
        seen,
      )
    }
    JSXChild::Fragment(node) => {
      let children = &mut node.children.iter_mut().collect() as *mut _;
      process_children(
        true,
        unsafe { &mut *children },
        context,
        context_block,
        seen,
      )
    }
    JSXChild::ExpressionContainer(node) => {
      if let Some(expression) = node.expression.as_expression_mut() {
        match expression
          .without_parentheses_mut()
          .get_inner_expression_mut()
        {
          Expression::ConditionalExpression(expression) => {
            return Some(process_conditional_expression(
              expression,
              unsafe { &mut *context_node },
              context,
              context_block,
              parent_node,
            ));
          }
          _ => process_interpolation(
            unsafe { &mut *context_node },
            context,
            context_block,
            parent_node,
            seen,
          ),
        }
      } else {
        dynamic.flags |= DynamicFlag::NonTemplate as i32;
      }
    }
    JSXChild::Text(node) => {
      // Check if this is a root-level text node (parent is ROOT or fragment)
      // Root-level text nodes go through createNode() which doesn't need escaping
      // Element children go through innerHTML which needs escaping
      let parent_directives = &context.parent_directives.borrow();
      let is_root_text = RootNode::is_root(parent_node)
        || parent_directives.is_component
        || parent_directives.is_custom_element
        || parent_directives.is_template;
      // Unescaped text becomes a template of its own, and the runtime only turns
      // such a template into a text node when it does not start with "<" (see
      // `template()` in runtime-vapor). Text that does start with "<" has to be
      // materialized imperatively, or it would be parsed as html instead.
      if is_root_text && resolve_jsx_text(node).starts_with('<') {
        register_create_nodes(
          &mut vec![unsafe { &mut *context_node }],
          context,
          context_block,
          seen,
        );
        return None;
      }
      // The parser foster-parents text other than whitespace in front of the
      // table, so it is written as a placeholder and filled from the runtime.
      if !is_root_text
        && foster_parents_text(context)
        && !resolve_jsx_text(node).trim_ascii().is_empty()
      {
        let values =
          process_text_like_expressions(&mut vec![unsafe { &mut *context_node }], context, seen);
        register_text_placeholder(values, context, context_block);
        return None;
      }
      let value = if is_root_text {
        resolve_jsx_text(node)
      } else {
        escape_html(resolve_jsx_text(node))
      };
      if !value.is_empty() {
        let mut template = context.template.borrow_mut();
        *template = format!("{}{}", template, value);
      } else {
        dynamic.flags |= DynamicFlag::NonTemplate as i32;
      }
    }
    _ => (),
  };
  None
}

fn process_children<'a>(
  is_fragment: bool,
  children: &'a mut Vec<&mut JSXChild<'a>>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  seen: &mut HashSet<u32>,
) {
  if !children.is_empty() {
    let mut has_interp = false;
    let mut is_all_text_like = true;
    for child in children.iter() {
      if let JSXChild::ExpressionContainer(child) = child {
        let exp = child.expression.as_expression();
        if if let Some(exp) = exp {
          !matches!(
            exp.without_parentheses().get_inner_expression(),
            Expression::ConditionalExpression(_),
          )
        } else {
          false
        } {
          has_interp = true
        }
      } else if !matches!(child, JSXChild::Text(_)) {
        is_all_text_like = false
      }
    }

    // all text like with interpolation
    if !is_fragment && is_all_text_like && has_interp {
      process_text_container(children, context, context_block, seen)
    }
  }
}

fn process_interpolation<'a>(
  context_node: &'a mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  parent_node: &'a mut JSXChild<'a>,
  seen: &mut HashSet<u32>,
) {
  let Some(mut nodes) = collect_adjacent_text(context_node, parent_node as *mut _, context) else {
    return;
  };
  // Fragment-like parents have no template string to insert the text run into,
  // so it becomes a node of its own; anywhere else it fills a template slot.
  let parent_directives = &context.parent_directives.borrow();
  let is_fragment_like = RootNode::is_root(parent_node)
    || matches!(parent_node, JSXChild::Fragment(_))
    || parent_directives.is_template
    || parent_directives.is_component
    || parent_directives.is_custom_element;
  if is_fragment_like {
    register_create_nodes(&mut nodes, context, context_block, seen);
    return;
  }

  let values = process_text_like_expressions(&mut nodes, context, seen);
  register_text_placeholder(values, context, context_block);
}

/// Write a whitespace placeholder into the parent's template and fill it from
/// the runtime: the parser keeps whitespace in a table part, while text written
/// into the string would be moved out of it.
fn register_text_placeholder<'a>(
  values: Vec<Expression<'a>>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
) {
  if values.is_empty() {
    return;
  }

  let id = context.reference(&mut context_block.dynamic);
  let once = *context.in_v_once.borrow();
  context_block.dynamic.is_text = true;
  let mut template = context.template.borrow_mut();
  *template = format!("{} ", template);
  context.register_operation(
    context_block,
    OperationNode::SetNodes(SetNodesIRNode {
      set_nodes: true,
      element: id,
      once,
      values,
      generated: false,
    }),
    None,
  );
}

/// Whether the current element is a table part, whose text other than ascii
/// whitespace the parser foster-parents in front of the table.
pub(crate) fn foster_parents_text(context: &TransformContext<'_>) -> bool {
  let current = *context.ns.borrow();
  current.ns == 0 && current.tag.is_some_and(is_foster_parenting_tag)
}

fn collect_adjacent_text<'a>(
  context_node: &'a mut JSXChild<'a>,
  parent_node: *mut JSXChild<'a>,
  context: &TransformContext<'a>,
) -> Option<Vec<&'a mut JSXChild<'a>>> {
  let children = match unsafe { &mut *parent_node } {
    JSXChild::Element(e) => &mut e.children,
    JSXChild::Fragment(e) => &mut e.children,
    _ => return None,
  };
  let children_len = children.len();
  if children_len == 0 {
    return None;
  }
  let mut nodes = vec![];
  let mut index = *context.index.borrow() as usize;
  let current_index = index;
  let mut current_node = Some(context_node);
  // Include leading text that belongs to the same text run.
  if index > 0
    && let Some(JSXChild::Text(_)) = children.get(index - 1)
  {
    index -= 1;
  };

  let children_ptr = children as *mut oxc_allocator::Vec<JSXChild>;
  while index < children_len {
    let child = if current_index == index
      && let Some(current_node) = current_node.take()
    {
      current_node
    } else {
      &mut (unsafe { &mut *children_ptr })[index]
    };
    index += 1;
    if !is_text_like(child) {
      break;
    }
    nodes.push(child);
  }
  if nodes.is_empty() { None } else { Some(nodes) }
}

pub fn mark_non_template(node: &JSXChild, seen: &mut HashSet<u32>) {
  seen.insert(node.span().start);
}

fn register_create_nodes<'a>(
  nodes: &mut Vec<&'a mut JSXChild<'a>>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  seen: &mut HashSet<u32>,
) {
  let values = process_text_like_expressions(nodes, context, seen);
  if values.is_empty() {
    return;
  }
  let id = context.reference(&mut context_block.dynamic);
  let once = *context.in_v_once.borrow();
  context.register_operation(
    context_block,
    OperationNode::CreateNodes(CreateNodesIRNode {
      create_nodes: true,
      id,
      once,
      values,
    }),
    None,
  );
}

fn process_text_container<'a>(
  children: &'a mut Vec<&mut JSXChild<'a>>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  seen: &mut HashSet<u32>,
) {
  let values = process_text_like_expressions(children, context, seen);
  let text = concat_text_like_values(&values);
  // Text other than ascii whitespace in a table part is foster-parented in
  // front of the table by the parser, so it cannot be written into the
  // template string.
  match text {
    Some(text) if !(foster_parents_text(context) && !text.trim_ascii().is_empty()) => {
      *context.children_template.borrow_mut() = vec![escape_html(Cow::Owned(text))];
    }
    text => {
      // A single text node, like the `textContent` write it stands in for.
      let values = match text {
        Some(text) => {
          vec![Expression::new_string_literal(
            SPAN,
            Str::from_str_in(&text, context.ast),
            None,
            context.ast,
          )]
        }
        None => values,
      };
      *context.children_template.borrow_mut() = vec![Cow::Borrowed(" ")];
      let parent = context.reference(&mut context_block.dynamic);
      context.register_operation(
        context_block,
        OperationNode::GetTextChild(GetTextChildIRNode {
          get_text_child: true,
          parent,
        }),
        None,
      );
      let element = context.reference(&mut context_block.dynamic);
      context.register_operation(
        context_block,
        OperationNode::SetNodes(SetNodesIRNode {
          set_nodes: true,
          element,
          once: *context.in_v_once.borrow(),
          values,
          // indicates this node is generated, so prefix should be "x" instead of "n"
          generated: true,
        }),
        None,
      );
    }
  }
}

/// Concatenates the literal values of `values` into a single string, or `None`
/// as soon as one of them is not a literal.
fn concat_text_like_values<'a>(values: &[Expression<'a>]) -> Option<String> {
  let mut text = String::new();
  for value in values {
    text.push_str(get_text_like_value(value)?.as_ref());
  }
  Some(text)
}

fn process_text_like_expressions<'a>(
  nodes: &mut Vec<&mut JSXChild<'a>>,
  context: &'a TransformContext<'a>,
  seen: &mut HashSet<u32>,
) -> Vec<Expression<'a>> {
  let ast = context.ast;
  let mut values = vec![];
  for node in nodes {
    mark_non_template(node, seen);
    if is_empty_text(node) {
      continue;
    }
    values.push(match node {
      JSXChild::ExpressionContainer(node) => node
        .expression
        .to_expression_mut()
        .take_in(&context.allocator),
      JSXChild::Text(node) => Expression::new_string_literal(
        node.span,
        Str::from_str_in(&resolve_jsx_text(node), ast),
        None,
        ast,
      ),
      JSXChild::Element(node) => Expression::JSXElement(node.take_in_box(&context.allocator)),
      JSXChild::Fragment(node) => Expression::JSXFragment(node.take_in_box(&context.allocator)),
      JSXChild::Spread(node) => node.expression.take_in(&ast.allocator()),
    });
  }
  values
}

pub fn process_conditional_expression<'a>(
  node: &'a mut ConditionalExpression<'a>,
  context_node: &'a mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  parent_node: &'a mut JSXChild<'a>,
) -> Box<dyn FnOnce() + 'a> {
  let test = &mut node.test;
  let consequent = node
    .consequent
    .without_parentheses_mut()
    .get_inner_expression_mut()
    .take_in(&context.allocator);
  let alternate = node
    .alternate
    .without_parentheses_mut()
    .get_inner_expression_mut()
    .take_in(&context.allocator);

  let dynamic = &mut context_block.dynamic;
  dynamic.flags = dynamic.flags | DynamicFlag::NonTemplate as i32 | DynamicFlag::Insert as i32;
  let id = context.reference(dynamic);
  let block = context_block as *mut BlockIRNode;
  let exit_block = context.create_block(
    context_node,
    unsafe { &mut *block },
    consequent,
    false,
    Some(parent_node),
  );

  let is_const_test = is_constant_node(test);
  let test = test.take_in(&context.allocator);
  let allow_no_scope = context_block.root;
  Box::new(move || {
    let block = exit_block();
    let in_v_once = *context.in_v_once.borrow();

    let mut operation = IfIRNode {
      id,
      block_shape: encode_if_block_shape(&block, None, allow_no_scope),
      positive: block,
      index: context.next_if_index(1),
      once: in_v_once || is_const_test,
      condition: test,
      negative: None,
      parent: None,
      anchor: None,
      append_index: None,
      operation_index: Some(*context.operation_index.borrow()),
      effect_index: Some(*context.order.borrow()),
      slot_root: false,
    };
    let _context_block = context_block as *mut BlockIRNode;
    set_negative(
      alternate,
      &mut operation,
      context_node,
      context,
      unsafe { &mut *_context_block },
      parent_node,
    );
    context_block.dynamic.operation = Some(Box::new(OperationNode::If(operation)));

    if let Some(OperationNode::If(head)) = context_block.dynamic.operation.as_deref_mut() {
      context.if_heads.borrow_mut().push((head, in_v_once));
    };
  })
}

fn set_negative<'a>(
  mut node: Expression<'a>,
  operation: &mut IfIRNode<'a>,
  context_node: &mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  context_block: &'a mut BlockIRNode<'a>,
  parent_node: &'a mut JSXChild<'a>,
) {
  let node = node.without_parentheses_mut().get_inner_expression_mut();
  let allow_no_scope = context_block.root;
  if let Expression::ConditionalExpression(node) = node {
    let node = node as *mut oxc_allocator::Box<ConditionalExpression>;
    let _context_block = context_block as *mut BlockIRNode;
    let exit_block = context.create_block(
      context_node,
      unsafe { &mut *_context_block },
      unsafe { &mut *node }
        .consequent
        .without_parentheses_mut()
        .get_inner_expression_mut()
        .take_in(&context.allocator),
      false,
      Some(parent_node),
    );
    context.transform_node(Some(unsafe { &mut *_context_block }), Some(parent_node));
    let block = exit_block();
    let test = &mut unsafe { &mut *node }.test;
    let mut negative = IfIRNode {
      id: -1,
      block_shape: VaporBlockShape::Empty as i32,
      once: *context.in_v_once.borrow() || is_constant_node(test),
      condition: test.take_in(&context.allocator),
      positive: block,
      index: context.next_if_index(1),
      negative: None,
      anchor: None,
      append_index: None,
      parent: None,
      operation_index: None,
      effect_index: None,
      slot_root: false,
    };
    set_negative(
      unsafe { &mut *node }.alternate.take_in(&context.allocator),
      &mut negative,
      context_node,
      context,
      context_block,
      parent_node,
    );
    operation.negative = Some(Box::new(Either::B(negative)));
  } else {
    let block = context_block as *mut BlockIRNode;
    let exit_block = context.create_block(
      context_node,
      unsafe { &mut *block },
      node.take_in(&context.allocator),
      false,
      Some(parent_node),
    );
    context.transform_node(Some(context_block), Some(parent_node));
    let block = exit_block();
    operation.negative = Some(Box::new(Either::A(block)));
  }

  if let Some(negative) = operation.negative.as_mut()
    && let Either::B(negative) = negative.as_mut()
  {
    negative.block_shape = encode_if_block_shape(&negative.positive, None, allow_no_scope)
  }
  operation.block_shape = encode_if_block_shape(
    &operation.positive,
    operation.negative.as_deref(),
    allow_no_scope,
  )
}
