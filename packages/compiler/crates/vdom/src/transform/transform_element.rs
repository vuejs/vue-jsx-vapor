use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::{
  ArrayExpression, Expression, JSXAttribute, JSXAttributeItem, JSXAttributeName, JSXAttributeValue,
  JSXChild, JSXClosingElement, JSXElement, JSXElementName, JSXExpression, JSXOpeningElement,
  ObjectProperty, ObjectPropertyKind, PropertyKey, Str,
};
use std::borrow::Cow;

use indexmap::IndexSet;
use napi::{Either, bindgen_prelude::Either3};

use oxc_ast::builder::AstBuilder;
use oxc_span::{GetSpan, SPAN};

use crate::{
  ast::{NodeTypes, VNodeCall},
  transform::{
    DirectiveTransformResult, Directives, TransformContext, cache_static::get_constant_type,
    transform_slot_outlet::transform_slot_outlet, transform_transition::transform_transition,
    v_bind::transform_v_bind, v_html::transform_v_html, v_model::transform_v_model,
    v_on::transform_v_on, v_show::transform_v_show, v_slot::build_slots, v_text::transform_v_text,
  },
};

use common::{
  ast::RootNode,
  check::{
    get_directive_name, is_built_in_directive, is_event, is_reserved_prop, is_slots_component,
  },
  directive::{DirectiveNode, resolve_directive, resolve_prop_name},
  error::ErrorCodes,
  patch_flag::PatchFlags,
  text::{camelize, get_tag_name, to_valid_asset_id},
};

/// # SAFETY
/// generate a JavaScript AST for this element's codegen
pub unsafe fn transform_element<'a>(
  directives: &mut Directives<'a>,
  context_node: *mut JSXChild<'a>,
  context: &'a TransformContext<'a>,
  parent_node: &'a mut JSXChild<'a>,
) -> Option<Box<dyn FnOnce() + 'a>> {
  let ast = context.ast;
  // <></> => <Fragment></Fragment>
  if let JSXChild::Fragment(node) = unsafe { &mut *context_node }
    // skip v-if / v-for generated fragment
    && node.span.end > node.span.start
  {
    let name = JSXElementName::new_identifier(
      SPAN,
      Str::from_str_in(context.options.helper("_Fragment"), ast),
      ast,
    );
    *unsafe { &mut *context_node } = JSXChild::new_element(
      node.span,
      JSXOpeningElement::boxed(
        node.opening_fragment.span,
        name.clone_in(context.allocator),
        None,
        ArenaVec::new_in(ast),
        ast,
      ),
      node.children.take_in(&context.allocator),
      Some(JSXClosingElement::boxed(
        node.closing_fragment.span,
        name,
        ast,
      )),
      ast,
    );
    directives.is_component = true;
    if let JSXChild::Element(node) = unsafe { &mut *context_node } {
      directives.tag_name = get_tag_name(node, context.options);
    };
  };

  let JSXChild::Element(node) = (unsafe { &mut *context_node }) else {
    return None;
  };

  // The goal of the transform is to create a codegenNode implementing the
  // VNodeCall interface.
  let vnode_tag = directives.tag_name;
  let is_slots = is_slots_component(directives.tag_name);
  if vnode_tag == "slot" || is_slots {
    unsafe { transform_slot_outlet(directives, is_slots, context_node, context) };
    return None;
  }
  if matches!(vnode_tag, "Transition" | "TransitionGroup") {
    transform_transition(node, context);
  }
  let is_component = directives.is_component;
  let parent_span = parent_node.span();
  let is_fragment = vnode_tag == "Fragment" || vnode_tag == "_Fragment";
  // <svg>, <foreignObject> and <math> must be forced into blocks so that block
  // updates inside get proper isSVG flag at runtime. (#639, #643)
  // This is technically web-specific, but splitting the logic out of core
  // leads to too much unnecessary complexity.
  //
  // It has to be kept in `is_block_required` as well, not just folded into
  // `should_use_block`: a stable `v-for` demotes its child back to a plain
  // vnode unless the child insists on being a block (see `transform_v_for`),
  // and losing the block loses the namespace on update.
  let mut is_block_required =
    !is_component && (vnode_tag == "svg" || vnode_tag == "foreignObject" || vnode_tag == "math");

  let mut should_use_block = RootNode::is_single_root(parent_node.span())
    || RootNode::is_fragment(parent_node)
    || vnode_tag == "Teleport"
    || vnode_tag == "Suspense"
    || is_fragment
      && (context.v_if_map.borrow().contains_key(&parent_span) // conditional expression
        || (parent_span.start > parent_span.end && (parent_span.start - parent_span.end) > 3)) // template with v-if / v-for
    || is_block_required;

  let _node = node as *mut oxc_allocator::Box<JSXElement>;
  let props_build_result = build_props(
    directives,
    unsafe { &mut *_node },
    context,
    is_component,
    false,
  );

  let vnode_props = props_build_result.props;
  let mut vnode_children = None;
  let mut patch_flag = props_build_result.patch_flag;
  let dynamic_prop_names = props_build_result.dynamic_prop_names;
  let needs_patch = props_build_result.needs_patch;
  if props_build_result.is_block_required {
    is_block_required = true;
  }
  let vnode_directives = props_build_result.directives;
  if props_build_result.should_use_block {
    should_use_block = true;
  }

  let directives_ptr = directives as *mut _;
  // perform the work on exit, after all child expressions have been
  // processed and merged.
  Some(Box::new(move || {
    // children
    let node_span = node.span;
    let children = &mut node.children;
    if !children.is_empty() {
      if vnode_tag == "KeepAlive" {
        // Although a built-in component, we compile KeepAlive with raw children
        // instead of slot functions so that it can be used inside Transition
        // or other Transition-wrapping HOCs.
        // To ensure correct updates with block optimizations, we need to:
        // 1. Force keep-alive into a block. This avoids its children being
        //    collected by a parent block.
        should_use_block = true;
        // 2. Force keep-alive to always be updated, since it uses raw children.
        patch_flag |= PatchFlags::DynamicSlots as i32;
      }

      let should_build_as_slots = is_component
        && vnode_tag != "Teleport" // Teleport is not a real component and has dedicated runtime handling
        && vnode_tag != "KeepAlive"; // explained above.

      if is_fragment && should_use_block {
        patch_flag |= PatchFlags::StableFragment as i32;
      }

      vnode_children = Some(if should_build_as_slots {
        let (slots, has_dynamic_slots) =
          build_slots(unsafe { &mut *directives_ptr }, node, context);

        if has_dynamic_slots {
          patch_flag |= PatchFlags::DynamicSlots as i32
        }
        Either3::C(slots)
      } else if children.len() == 1 && vnode_tag != "Teleport" {
        let child = children.get_mut(0).unwrap();
        // pass directly if the only child is a text node
        // (plain / interpolation / expression)
        if matches!(child, JSXChild::Text(child) if context.codegen_map.borrow().get(&child.span).is_none())
          || if let JSXChild::ExpressionContainer(child) = child
            && let Some(exp) = child.expression.as_expression()
            && exp.span() != SPAN
          {
            exp.is_literal()
          } else {
            false
          }
        {
          Either3::A(child as *mut _)
        } else {
          Either3::B(&mut node.children as *mut _)
        }
      } else {
        Either3::B(&mut node.children as *mut _)
      });
    }

    // patchFlag & dynamicPropNames
    let vnode_dynamic_props = if !dynamic_prop_names.is_empty() {
      if !is_fragment && is_component {
        should_use_block = true;
      }
      Some(Expression::new_array_expression(
        SPAN,
        ArenaVec::from_iter_in(
          dynamic_prop_names.into_iter().map(|name| {
            if name.starts_with("\"") {
              Expression::new_identifier(SPAN, Str::from_str_in(&name, ast), ast)
            } else {
              Expression::new_string_literal(SPAN, Str::from_str_in(&name, ast), None, ast)
            }
            .into()
          }),
          ast,
        ),
        ast,
      ))
    } else {
      None
    };

    let vnode_call = VNodeCall {
      tag: vnode_tag,
      props: vnode_props,
      children: vnode_children,
      patch_flag: if patch_flag == 0 {
        None
      } else {
        Some(patch_flag)
      },
      dynamic_props: vnode_dynamic_props,
      directives: vnode_directives,
      is_block: should_use_block,
      is_block_required,
      needs_patch: needs_patch
        && (patch_flag == 0 || patch_flag == PatchFlags::NeedHydration as i32),
      disable_tracking: false,
      is_component,
      v_for: None,
      v_if: None,
      loc: SPAN,
    };
    context
      .codegen_map
      .borrow_mut()
      .insert(node_span, NodeTypes::VNodeCall(vnode_call));

    if is_component {
      context
        .options
        .slot_scopes
        .borrow_mut()
        .shift_remove(&node_span);
    }
  }))
}

pub struct PropsResult<'a> {
  pub props: Option<Expression<'a>>,
  pub directives: Option<ArrayExpression<'a>>,
  pub patch_flag: i32,
  pub dynamic_prop_names: IndexSet<Cow<'a, str>>,
  pub should_use_block: bool,
  pub name_prop: Option<JSXAttribute<'a>>,
  pub needs_patch: bool,
  pub is_block_required: bool,
}

pub fn build_props<'a>(
  directives: &Directives<'a>,
  node: &'a mut JSXElement<'a>,
  context: &'a TransformContext<'a>,
  is_component: bool,
  collect_name: bool,
) -> PropsResult<'a> {
  let ast = context.ast;
  let _node = node as *mut JSXElement;
  let props = &mut (unsafe { &mut *_node }).opening_element.attributes;
  let mut name_prop = None;
  if props.is_empty() {
    return PropsResult {
      props: None,
      directives: None,
      patch_flag: 0,
      dynamic_prop_names: IndexSet::new(),
      should_use_block: false,
      name_prop,
      is_block_required: false,
      needs_patch: false,
    };
  }

  let mut properties: oxc_allocator::Vec<ObjectPropertyKind> = ArenaVec::new_in(ast);
  let mut merge_args: oxc_allocator::Vec<Expression> = ArenaVec::new_in(ast);
  let mut runtime_directives = vec![];
  let has_children = !node.children.is_empty();
  let mut should_use_block = false;
  let mut is_block_required = false;

  // patchFlag analysis
  let mut patch_flag = 0;
  let mut has_ref = false;
  let mut has_class_binding = false;
  let mut has_style_binding = false;
  let mut has_hydration_event_binding = false;
  let mut has_dynamic_keys = false;
  let mut has_vnode_hook = false;
  let mut dynamic_prop_names = IndexSet::new();

  // mark template ref on v-for
  let ref_v_for_marker = || -> Option<ObjectPropertyKind> {
    if *context.options.in_v_for.borrow() > 0 {
      Some(ObjectPropertyKind::new_object_property(
        SPAN,
        PropertyKey::new_static_identifier(SPAN, "ref_for", ast),
        Expression::new_boolean_literal(SPAN, true, ast),
        false,
        ast,
      ))
    } else {
      None
    }
  };

  let has_ref_ptr = &mut has_ref as *mut _;
  let has_dynamic_keys_ptr = &mut has_dynamic_keys as *mut _;
  let mut analyze_patch_flag = |prop: &ObjectPropertyKind<'a>, has_jsx: bool| {
    let ObjectPropertyKind::ObjectProperty(prop) = prop else {
      return;
    };
    let ObjectProperty { key, .. } = prop.as_ref();
    let mut value = &prop.value;
    if !key.is_computed() {
      let name = key
        .name()
        .and_then(|name| name.into_cow_str())
        .unwrap_or_default();
      let is_event_handler = is_event(&name);
      if is_event_handler && !is_component &&
      // omit the flag for click handlers because hydration gives click
      // dedicated fast path.
      name.to_lowercase() != "onclick" &&
      // omit v-model handlers
      name != "\"onUpdate:modelValue\"" &&
      // omit onVnodeXXX hooks
      !is_reserved_prop(&name)
      {
        has_hydration_event_binding = true
      }

      if is_event_handler && is_reserved_prop(&name) {
        has_vnode_hook = true
      }

      if name == "ref" {
        *unsafe { &mut *has_ref_ptr } = true;
      }

      if is_event_handler
        && let Expression::CallExpression(call_expr) = value
        && let Some(arg) = call_expr.arguments.first()
      {
        // handler wrapped with internal helper e.g. withModifiers(fn)
        // extract the actual expression
        value = arg.to_expression();
      }

      if (!has_jsx || value.is_function())
        && (matches!(value, Expression::LogicalExpression(value) if value.span() == SPAN)
          || (get_constant_type(
            Either::B(value),
            context,
            &mut context.codegen_map.borrow_mut(),
          ) as i32)
            > 0)
      {
        // skip if the prop is a cached handler or has constant values
        return;
      }

      if name == "class" {
        has_class_binding = true;
        if is_component {
          dynamic_prop_names.insert(name);
        }
      } else if name == "style" {
        has_style_binding = true;
        if is_component {
          dynamic_prop_names.insert(name);
        }
      } else if name != "ref" && name != "key" {
        dynamic_prop_names.insert(name.clone());
      }
    } else {
      *unsafe { &mut *has_dynamic_keys_ptr } = true;
    }
  };

  let properties = &mut properties;
  for prop in props {
    // static attribute
    match prop {
      JSXAttributeItem::Attribute(prop) => {
        if let Some(JSXAttributeValue::ExpressionContainer(value)) = &prop.value
          && matches!(value.expression, JSXExpression::EmptyExpression(_))
        {
          continue;
        }
        let ast = context.ast;
        let name_splited = resolve_prop_name(match &prop.name {
          JSXAttributeName::Identifier(name) => name.name.as_str(),
          JSXAttributeName::NamespacedName(name) => name.namespace.name.as_str(),
        });
        let Some((name, modifiers)) = name_splited.split_first() else {
          unreachable!()
        };
        if collect_name && *name == "name" {
          name_prop = Some(prop.take_in(&context.allocator));
          continue;
        }

        let dir_name = get_directive_name(name);
        if dir_name == "bind" && *name == "ref" {
          has_ref = true;
          if let Some(marker) = ref_v_for_marker() {
            properties.push(marker)
          };
        }

        // skip v-slot - it is handled by its dedicated transform.
        if dir_name == "slot" {
          if !is_component {
            context.options.on_error.as_ref()(ErrorCodes::VSlotMisplaced.message(), prop.span);
          }
          continue;
        }
        // skip v-once/v-memo - they are handled by dedicated transforms.
        if dir_name == "once" || dir_name == "memo" {
          continue;
        }

        if dir_name == "on" {
          // skip v-on in SSR compilation
          if context.options.ssr {
            continue;
          }

          if prop.name.get_identifier().name == "v-on" {
            has_dynamic_keys = true;
            if let Some(value) = &mut prop.value
              && let Some(expression) = context.jsx_attribute_value_to_expression(value)
            {
              // v-on={obj} -> toHandlers(obj)
              if !properties.is_empty() {
                merge_args.push(Expression::new_object_expression(
                  node.span,
                  dedupe_properties(properties, ast),
                  ast,
                ));
              }
              let mut args = ArenaVec::from_value_in(expression.into(), ast);
              if !is_component {
                args.push(Expression::new_boolean_literal(SPAN, true, ast).into())
              }
              merge_args.push(Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(
                  SPAN,
                  Str::from_str_in(context.options.helper("_toHandlers"), ast),
                  ast,
                ),
                None,
                args,
                false,
                ast,
              ));
            } else {
              context.options.on_error.as_ref()(ErrorCodes::VOnNoExpression.message(), prop.span);
            }
            continue;
          }
        }

        if let Some(DirectiveTransformResult {
          props,
          runtime,
          has_jsx,
        }) = match dir_name {
          "bind" => {
            // #938: elements with dynamic keys should be forced into blocks
            if *name == "key"
              && !prop
                .value
                .as_ref()
                .map(|value| matches!(value, JSXAttributeValue::StringLiteral(_)))
                .unwrap_or_default()
            {
              should_use_block = true
            }
            // force hydration for prop with .prop modifier
            if modifiers.contains(&"prop") {
              patch_flag |= PatchFlags::NeedHydration as i32;
            }
            transform_v_bind(prop, node, context)
          }
          "on" => {
            // inline before-update hooks need to force block so that it is invoked
            // before children
            if has_children && *name == "onVnodeBeforeUpdate" {
              should_use_block = true;
              is_block_required = true;
            }
            transform_v_on(prop, context)
          }
          "model" => transform_v_model(directives, prop, node, context),
          "show" => transform_v_show(prop, context),
          "html" => transform_v_html(prop, node, context),
          "text" => transform_v_text(prop, node, context),
          _ => {
            if !is_built_in_directive(dir_name) {
              let runtime = if dir_name
                .chars()
                .nth(1)
                .map(|c| c.is_uppercase())
                .unwrap_or_default()
              {
                Cow::Borrowed(*name)
              } else {
                let semantic = &context.options.semantic.borrow();
                let scope_id = semantic.nodes().get_node(node.node_id()).scope_id();
                let camelize_name = camelize(Cow::Borrowed(name));
                if semantic
                  .scoping()
                  .find_binding(scope_id, camelize_name.as_ref().into())
                  .is_some()
                {
                  camelize_name
                } else {
                  // inject statement for resolving directive
                  context.options.helper("_resolveDirective");
                  context.directives.borrow_mut().insert(dir_name);
                  Cow::Owned(to_valid_asset_id(dir_name, "directive"))
                }
              };
              runtime_directives.push(
                build_directive_args(resolve_directive(prop, context.ast), context, &runtime)
                  .into(),
              );
              // custom dirs may use beforeUpdate so they need to force blocks
              // to ensure before-update gets called before children update
              if has_children {
                should_use_block = true;
                is_block_required = true;
              }
            }
            None
          }
        } {
          if has_jsx {
            should_use_block = true;
          }
          if !context.options.ssr {
            props.iter().for_each(|prop| {
              analyze_patch_flag(prop, has_jsx);
            });
          }
          properties.extend(props);
          if let Some(runtime) = runtime {
            runtime_directives.push(runtime.into());
          }
        };
      }
      JSXAttributeItem::SpreadAttribute(prop) => {
        has_dynamic_keys = true;
        // #10696 in case a {...obj} object contains ref
        if let Some(marker) = ref_v_for_marker() {
          properties.push(marker)
        };
        if !properties.is_empty() {
          merge_args.push(Expression::new_object_expression(
            node.span,
            dedupe_properties(properties, ast),
            ast,
          ));
        }
        merge_args.push(prop.argument.take_in(&ast.allocator()));
      }
    }
  }

  // has {...object} or v-on={object}, wrap with mergeProps
  let mut props_expression = if !merge_args.is_empty() {
    // close up any not-yet-merged props
    if !properties.is_empty() {
      merge_args.push(Expression::new_object_expression(
        node.span,
        dedupe_properties(properties, ast),
        ast,
      ));
    }
    if merge_args.len() > 1 {
      let merge_props = if context.options.merge_props {
        context.options.helper("_mergeProps")
      } else {
        if !matches!(merge_args[0], Expression::ObjectExpression(_)) {
          merge_args.insert(
            0,
            Expression::new_object_expression(SPAN, ArenaVec::new_in(ast), ast),
          );
        }
        "Object.assign"
      };
      Some(Expression::new_call_expression(
        node.span,
        Expression::new_identifier(SPAN, Str::from_str_in(merge_props, ast), ast),
        None,
        ArenaVec::from_iter_in(merge_args.into_iter().map(|arg| arg.into()), ast),
        false,
        ast,
      ))
    } else {
      // no need for a mergeProps call
      Some(merge_args.remove(0))
    }
  } else if !properties.is_empty() {
    Some(Expression::new_object_expression(
      node.span,
      dedupe_properties(properties, ast),
      ast,
    ))
  } else {
    None
  };

  // patchFlag analysis
  if has_dynamic_keys {
    patch_flag |= PatchFlags::FullProps as i32;
  } else {
    if has_class_binding && !is_component {
      patch_flag |= PatchFlags::Class as i32;
    }
    if has_style_binding && !is_component {
      patch_flag |= PatchFlags::Style as i32;
    }
    if !dynamic_prop_names.is_empty() {
      patch_flag |= PatchFlags::Props as i32;
    }
    if has_hydration_event_binding {
      patch_flag |= PatchFlags::NeedHydration as i32;
    }
  }
  let needs_patch = (patch_flag == 0 || patch_flag == PatchFlags::NeedHydration as i32)
    && (has_ref || has_vnode_hook || !runtime_directives.is_empty());
  if !should_use_block && needs_patch {
    patch_flag |= PatchFlags::NeedPatch as i32;
  }

  // pre-normalize props, SSR is skipped for now
  if !context.options.ssr
    && let Some(props_expression) = &mut props_expression
  {
    match props_expression {
      Expression::ObjectExpression(object_expression) => {
        // means that there is no v-bind,
        // but still need to deal with dynamic key binding
        let mut class_prop = None;
        let mut style_prop = None;
        let mut has_dynamic_key = false;

        for property in &mut object_expression.properties {
          if let ObjectPropertyKind::ObjectProperty(property) = property {
            let key = &property.key;
            let name = key
              .name()
              .and_then(|name| name.into_cow_str())
              .unwrap_or_default();
            if !key.is_computed() {
              if name == "class" {
                class_prop = Some(property);
              } else if name == "style" {
                style_prop = Some(property);
              }
            } else if !is_event(&name) {
              has_dynamic_key = true;
            }
          }
        }

        // no dynamic key
        if !has_dynamic_key {
          if let Some(class_prop) = class_prop
            && !matches!(class_prop.value, Expression::StringLiteral(_))
          {
            class_prop.value = Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(context.options.helper("_normalizeClass"), ast),
                ast,
              ),
              None,
              ArenaVec::from_value_in(class_prop.value.take_in(&ast.allocator()).into(), ast),
              false,
              ast,
            )
          }
          if let Some(style_prop) = style_prop
            // the static style is compiled into an object,
            // so use `hasStyleBinding` to ensure that it is a dynamic style binding
            && (has_style_binding || matches!(style_prop.value, Expression::ArrayExpression(_)))
          {
            style_prop.value = Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(context.options.helper("_normalizeStyle"), ast),
                ast,
              ),
              None,
              ArenaVec::from_value_in(style_prop.value.take_in(&ast.allocator()).into(), ast),
              false,
              ast,
            )
          }
        } else {
          // dynamic key binding, wrap with `normalizeProps`
          *props_expression = Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(
              SPAN,
              Str::from_str_in(context.options.helper("_normalizeProps"), ast),
              ast,
            ),
            None,
            ArenaVec::from_value_in(props_expression.take_in(&ast.allocator()).into(), ast),
            false,
            ast,
          )
        }
      }
      // mergeProps call, do nothing
      Expression::CallExpression(_) => (),
      // single v-bind
      _ => {
        *props_expression = Expression::new_call_expression(
          SPAN,
          Expression::new_identifier(
            SPAN,
            Str::from_str_in(context.options.helper("_normalizeProps"), ast),
            ast,
          ),
          None,
          ArenaVec::from_value_in(
            Expression::new_call_expression(
              SPAN,
              Expression::new_identifier(
                SPAN,
                Str::from_str_in(context.options.helper("_guardReactiveProps"), ast),
                ast,
              ),
              None,
              ArenaVec::from_value_in(props_expression.take_in(&ast.allocator()).into(), ast),
              false,
              ast,
            )
            .into(),
            ast,
          ),
          false,
          ast,
        )
      }
    }
  }

  let directives = if !runtime_directives.is_empty() {
    Some(ArrayExpression::new(
      SPAN,
      ArenaVec::from_iter_in(runtime_directives, ast),
      ast,
    ))
  } else {
    None
  };

  PropsResult {
    props: props_expression,
    directives,
    patch_flag,
    dynamic_prop_names,
    should_use_block,
    name_prop,
    needs_patch,
    is_block_required,
  }
}

// Dedupe props in an object literal.
// Literal duplicated attributes would have been warned during the parse phase,
// however, it's possible to encounter duplicated `onXXX` handlers with different
// modifiers. We also need to merge static and dynamic class / style attributes.
pub fn dedupe_properties<'a>(
  properties: &mut oxc_allocator::Vec<'a, ObjectPropertyKind<'a>>,
  ast: &'a AstBuilder<'a>,
) -> oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> {
  let mut deduped = ArenaVec::new_in(ast);

  for mut property in properties.drain(..) {
    match &mut property {
      // dynamic keys are always allowed
      ObjectPropertyKind::SpreadProperty(_) => deduped.push(property),
      ObjectPropertyKind::MethodProperty(_) => deduped.push(property),
      ObjectPropertyKind::ObjectProperty(prop) => {
        if prop.key.is_computed() {
          deduped.push(property);
        } else if let Some(name) = prop.key.name().and_then(|name| name.into_cow_str()) {
          let name = name.as_ref();
          if (name == "style" || name == "class" || is_event(name))
            && let Some(existing) = deduped.iter_mut().find(|i| match i {
              ObjectPropertyKind::ObjectProperty(i) => i
                .key
                .name()
                .and_then(|key_name| key_name.into_cow_str())
                .map(|key_name| key_name.as_ref() == name)
                .unwrap_or_default(),
              ObjectPropertyKind::SpreadProperty(_) | ObjectPropertyKind::MethodProperty(_) => {
                false
              }
            })
            && let ObjectPropertyKind::ObjectProperty(existing) = existing
          {
            if let Expression::ArrayExpression(value) = &mut existing.value {
              value
                .elements
                .push(prop.value.take_in(&ast.allocator()).into());
            } else {
              existing.value = Expression::new_array_expression(
                existing.span(),
                ArenaVec::from_array_in(
                  [
                    existing.value.take_in(&ast.allocator()).into(),
                    prop.value.take_in(&ast.allocator()).into(),
                  ],
                  ast,
                ),
                ast,
              )
            }
          } else {
            deduped.push(property.take_in(&ast.allocator()));
          };
        }
      }
    }
  }

  deduped
}

pub fn build_directive_args<'a>(
  mut dir: DirectiveNode<'a>,
  context: &'a TransformContext<'a>,
  runtime: &str,
) -> Expression<'a> {
  let ast = context.ast;
  let mut dir_args = ArenaVec::new_in(ast);
  // built-in directive with runtime
  dir_args.push(Expression::new_identifier(
    SPAN,
    Str::from_str_in(runtime, ast),
    ast,
  ));
  let exp_is_none = dir.exp.is_none();
  if let Some(exp) = dir.exp.as_mut() {
    dir_args.push(context.process_expression(exp).0);
  }
  let arg_is_none = dir.arg.is_none();
  if let Some(arg) = dir.arg.take() {
    dir_args.push(arg)
  }
  if !dir.modifiers.is_empty() {
    if arg_is_none {
      if exp_is_none {
        dir_args.push(Expression::new_identifier(SPAN, "void 0", ast));
      }
      dir_args.push(Expression::new_identifier(SPAN, "void 0", ast));
    }
    dir_args.push(Expression::new_object_expression(
      SPAN,
      ArenaVec::from_iter_in(
        dir.modifiers.iter().map(|modifier| {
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
    ))
  }

  Expression::new_array_expression(
    SPAN,
    ArenaVec::from_iter_in(dir_args.into_iter().map(|arg| arg.into()), ast),
    ast,
  )
}
