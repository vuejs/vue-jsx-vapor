use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
  ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, FunctionBody, JSXAttribute,
  JSXAttributeItem, JSXAttributeName, JSXElement, StringLiteral,
};
use oxc_str::JSStr;
use std::borrow::Cow;

use common::{
  check::{is_delegated_event, is_keyboard_event},
  directive::{Directives, Modifiers, resolve_modifiers},
  error::ErrorCodes,
  expression::jsx_attribute_value_to_expression,
};

use oxc_span::SPAN;

use crate::{
  ir::index::{BlockIRNode, OperationNode, SetEventIRNode},
  transform::{DirectiveTransformResult, TransformContext},
};

pub fn transform_v_on<'a>(
  directives: &Directives,
  dir: &'a mut JSXAttribute<'a>,
  node: &JSXElement<'a>,
  context: &'a TransformContext<'a>,
  context_block: &mut BlockIRNode<'a>,
) -> Option<DirectiveTransformResult<'a>> {
  let ast = context.ast;
  let is_component = directives.is_component;

  let (name, name_loc) = match &dir.name {
    JSXAttributeName::Identifier(name) => (name.name.as_ref(), name.span),
    JSXAttributeName::NamespacedName(name) => {
      (name.span.source_text(context.source_text), name.span)
    }
  };
  let replaced = format!("{}{}", name[2..3].to_lowercase(), &name[3..]);
  let mut splited = replaced.split("_").collect::<Vec<_>>();
  if !is_component {
    // `onClickCapture` — the trailing `AddEventListenerOptions` suffix is part
    // of the prop name, so fold it back into the modifier list.
    let (event, options) = split_camel_event_modifiers(splited[0]);
    if !options.is_empty() {
      splited[0] = event;
      splited.splice(1..1, options);
    }
  }
  let name_string = splited[0];
  let has_modifier = splited.len() > 1;
  let mut delegate_modifier = false;
  let modifiers = splited[1..]
    .iter()
    .filter_map(|modifier| {
      if *modifier == "delegate" {
        delegate_modifier = true;
        None
      } else {
        Some(*modifier)
      }
    })
    .collect::<Vec<_>>();

  let value = &mut dir.value;
  if value.is_none() && !has_modifier {
    context.options.on_error.as_ref()(ErrorCodes::VOnNoExpression.message(), dir.span);
  }

  let arg_value = if let Some(name) = name_string.strip_prefix("vue:") {
    let mut s = String::with_capacity(5 + name.len());
    s.push_str("vnode");
    let mut chars = name.chars();
    if let Some(c) = chars.next() {
      s.push(c.to_ascii_uppercase());
    }
    s.push_str(chars.as_str());
    s
  } else {
    name_string.to_string()
  };

  let is_slot_outlet = directives.tag_name == "slot";
  let is_element = !is_component && !directives.is_template && !is_slot_outlet;
  if is_element && (name_string.starts_with("vue:") || is_vnode_hook(&arg_value)) {
    context.options.on_warn.as_ref()(
      "onVue:xxx / onVnodeXxx per-element lifecycle events are not supported in Vapor mode and will be ignored."
        .to_string(),
      name_loc,
    );
    return None;
  }

  let mut event_name = arg_value;

  let exp = value
    .as_mut()
    .and_then(|value| jsx_attribute_value_to_expression(value, ast))
    .unwrap_or(Expression::new_arrow_function_expression(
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
        ArenaVec::new_in(ast),
        ast,
      )),
      ast,
    ));

  let Modifiers {
    keys: mut key_modifiers,
    non_keys: non_key_modifiers,
    options: event_option_modifiers,
  } = resolve_modifiers(&event_name, modifiers);

  if delegate_modifier && (is_component || is_slot_outlet) {
    context.options.on_warn.as_ref()(
      ".delegate modifier is only supported on native DOM elements. The modifier will be ignored."
        .to_string(),
      name_loc,
    );
  }

  let is_static_click = event_name == "click";

  // normalize click.right and click.middle since they don't actually fire
  if non_key_modifiers.iter().any(|modifier| modifier == "right") && is_static_click {
    event_name = "contextmenu".to_string();
  } else if non_key_modifiers
    .iter()
    .any(|modifier| modifier == "middle")
    && is_static_click
  {
    event_name = "mouseup".to_string();
  }

  // don't gen keys guard for non-keyboard events
  // if event name is dynamic, always wrap with keys guard
  if !key_modifiers.is_empty() && !is_keyboard_event(&event_name) {
    key_modifiers.clear();
  }

  // Only delegate if:
  // - no dynamic event name
  // - no event option modifiers (passive, capture, once)
  // - no handlers for the same static event on this element that use .stop
  let delegate = if !delegate_modifier || is_component {
    false
  } else if !is_delegated_event(&event_name) {
    context.options.on_warn.as_ref()(
      format!(
        ".delegate modifier is not supported on the \"{}\" event. The listener will be attached directly.",
        event_name
      ),
      name_loc,
    );
    false
  } else {
    event_option_modifiers.is_empty() && !has_stop_handler_for_static_event(node, &event_name)
  };

  let modifiers = Modifiers {
    keys: key_modifiers
      .into_iter()
      .map(|m| Cow::Owned(Cow::into_owned(m)))
      .collect::<Vec<_>>(),
    non_keys: non_key_modifiers
      .into_iter()
      .map(|m| Cow::Owned(Cow::into_owned(m)))
      .collect::<Vec<_>>(),
    options: event_option_modifiers
      .into_iter()
      .map(|m| Cow::Owned(Cow::into_owned(m)))
      .collect::<Vec<_>>(),
  };

  // a native listener whose key may collide with a spread or a `v-on` object is
  // emitted as a prop too, so codegen can merge every handler of a key into one
  // entry like mergeProps instead of attaching a second native listener
  let arg = StringLiteral::boxed(name_loc, JSStr::from_str_in(&event_name, ast), None, ast);

  if is_component || is_slot_outlet || directives.merges_listeners {
    return Some(DirectiveTransformResult {
      key: Expression::StringLiteral(arg),
      value: exp,
      to_display_string: false,
      handler: true,
      handler_modifiers: Some(modifiers),
      model: false,
      model_modifiers: None,
      modifier: None,
      runtime_camelize: false,
    });
  }

  let element = context.reference(&mut context_block.dynamic);
  context.register_operation(
    context_block,
    OperationNode::SetEvent(SetEventIRNode {
      set_event: true,
      element,
      value: exp,
      modifiers,
      delegate,
      effect: false,
      key: Expression::StringLiteral(arg),
    }),
    None,
  );
  None
}

fn is_vnode_hook(name: &str) -> bool {
  matches!(
    name,
    "vnodeBeforeMount"
      | "vnodeMounted"
      | "vnodeBeforeUpdate"
      | "vnodeUpdated"
      | "vnodeBeforeUnmount"
      | "vnodeUnmounted"
  )
}

fn has_stop_handler_for_static_event(node: &JSXElement, event_name: &str) -> bool {
  node.opening_element.attributes.iter().any(|prop| {
    let JSXAttributeItem::Attribute(prop) = prop else {
      return false;
    };
    let name = prop.name.get_identifier().name.as_str();
    if !name.starts_with("on") || !name.split('_').any(|modifier| modifier == "stop") {
      return false;
    }
    name.starts_with(&format!(
      "on{}{}",
      event_name[..1].to_uppercase(),
      &event_name[1..]
    ))
  })
}

// camelCase suffixes for the `AddEventListenerOptions` modifiers — they have to
// live in the prop name, so `onClickCapture` is the JSX spelling of
// `onClick_capture`. Handler-level modifiers (`stop`, `prevent`, key names, …)
// stay `_`-only, since they wrap the handler instead of the registration.
static CAMEL_EVENT_MODIFIERS: &[(&str, &str)] = &[
  ("Capture", "capture"),
  ("Once", "once"),
  ("Passive", "passive"),
];

// `clickCaptureOnce` -> (`click`, ["capture", "once"])
pub fn split_camel_event_modifiers(name: &str) -> (&str, Vec<&'static str>) {
  for (suffix, modifier) in CAMEL_EVENT_MODIFIERS {
    if let Some(rest) = name.strip_suffix(suffix).filter(|rest| !rest.is_empty()) {
      let (name, mut modifiers) = split_camel_event_modifiers(rest);
      modifiers.push(*modifier);
      return (name, modifiers);
    }
  }
  (name, vec![])
}
