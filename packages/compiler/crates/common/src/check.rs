use oxc_ast::AstKind;
use oxc_ast::ast::{
  ArrayExpressionElement, Expression, IdentifierReference, JSXAttributeItem, JSXAttributeName,
  JSXAttributeValue, JSXElement, JSXElementName, ObjectPropertyKind,
};
use oxc_span::GetSpan;
use phf::phf_set;

use crate::expression::is_globally_allowed;

pub fn is_constant_node(node: &Expression) -> bool {
  match node.without_parentheses().get_inner_expression() {
    // void 0, !true
    Expression::UnaryExpression(node) => is_constant_node(&node.argument),
    // 1 > 2
    Expression::LogicalExpression(node) => {
      is_constant_node(&node.left) && is_constant_node(&node.right)
    }
    // 1 + 2
    Expression::BinaryExpression(node) => {
      is_constant_node(&node.left) && is_constant_node(&node.right)
    }
    // 1 ? 2 : 3
    Expression::ConditionalExpression(node) => {
      is_constant_node(&node.test)
        && is_constant_node(&node.consequent)
        && is_constant_node(&node.alternate)
    }
    // (1, 2)
    Expression::SequenceExpression(node) => node.expressions.iter().all(is_constant_node),
    // `foo${1}`
    Expression::TemplateLiteral(node) => node.expressions.iter().all(is_constant_node),
    Expression::ParenthesizedExpression(node) => is_constant_node(&node.expression),
    Expression::NullLiteral(_)
    | Expression::BigIntLiteral(_)
    | Expression::RegExpLiteral(_)
    | Expression::StringLiteral(_)
    | Expression::BooleanLiteral(_)
    | Expression::NumericLiteral(_) => true,
    Expression::Identifier(node) => {
      let name = node.name.as_str();
      name == "undefined" || is_globally_allowed(name)
    }
    Expression::ObjectExpression(node) => {
      node.properties.iter().all(|prop| match prop {
        // { bar() {} } object methods are not considered static nodes
        ObjectPropertyKind::MethodProperty(_) => false,
        ObjectPropertyKind::ObjectProperty(prop) => {
          // { foo: 1 }
          (!prop.key.is_computed() || is_constant_node(prop.key.to_expression()))
            && is_constant_node(&prop.value)
        }
        ObjectPropertyKind::SpreadProperty(prop) => is_constant_node(&prop.argument),
      })
    }
    Expression::ArrayExpression(node) => {
      node.elements.iter().all(|element| {
        // [1, , 3]
        if let ArrayExpressionElement::Elision(_) = element {
          return true;
        }
        // [1, ...[2, 3]]
        if let ArrayExpressionElement::SpreadElement(element) = element {
          return is_constant_node(&element.argument);
        }
        // [1, 2]
        is_constant_node(element.to_expression())
      })
    }
    _ => false,
  }
}

// The tag/attribute tables below are `matches!` rather than `phf_set!`. `phf`
// hashes the key with SipHash13 first, which costs a flat ~15ns no matter how
// small the set is; a literal `match` compiles down to a length switch plus a
// few byte compares (1-4ns for every table here). These lookups all sit on the
// per-element path, so the difference is worth the hand-wrapped literal lists,
// which is also why they carry `#[rustfmt::skip]`. The three tables at the end
// that only `stringifyStatic` (or nothing at all) consults stay on `phf`:
// converting those too measured slower, because of the code they add.

// https://developer.mozilla.org/en-US/docs/Web/HTML/Element
static HTML_TAGS: phf::Set<&'static str> = phf_set! {
  "html", "body", "base", "head", "link", "meta", "style", "title", "address", "article", "aside",
  "footer", "header", "hgroup", "h1", "h2", "h3", "h4", "h5", "h6", "nav", "section", "div",
  "dd", "dl", "dt", "figcaption", "figure", "picture", "hr", "img", "li", "main", "math", "ol",
  "p", "pre", "ul", "a", "b", "abbr", "bdi", "bdo", "br", "cite", "code", "data", "dfn", "em",
  "i", "kbd", "mark", "q", "rp", "rt", "ruby", "s", "samp", "small", "span", "strong", "sub", "sup",
  "time", "u", "var", "wbr", "area", "audio", "map", "track", "video", "embed", "object", "param",
  "source", "canvas", "script", "noscript", "del", "ins", "caption", "col", "colgroup",
  "table", "thead", "tbody", "td", "th", "tr", "button", "datalist", "fieldset", "form", "input",
  "label", "legend", "meter", "optgroup", "option", "output", "progress", "select", "textarea", "details",
  "dialog", "menu", "summary", "template", "blockquote", "iframe", "tfoot",
};
pub fn is_html_tag(tag_name: &str) -> bool {
  HTML_TAGS.contains(tag_name)
}

// https://developer.mozilla.org/en-US/docs/Web/SVG/Element
#[rustfmt::skip]
pub fn is_svg_tag(tag_name: &str) -> bool {
  matches!(
    tag_name,
    "svg" | "animate" | "animateMotion" | "animateTransform" | "circle" | "clipPath"
      | "color-profile" | "defs" | "desc" | "discard" | "ellipse" | "feBlend" | "feColorMatrix"
      | "feComponentTransfer" | "feComposite" | "feConvolveMatrix" | "feDiffuseLighting"
      | "feDisplacementMap" | "feDistantLight" | "feDropShadow" | "feFlood" | "feFuncA"
      | "feFuncB" | "feFuncG" | "feFuncR" | "feGaussianBlur" | "feImage" | "feMerge"
      | "feMergeNode" | "feMorphology" | "feOffset" | "fePointLight" | "feSpecularLighting"
      | "feSpotLight" | "feTile" | "feTurbulence" | "filter" | "foreignObject" | "g" | "hatch"
      | "hatchpath" | "image" | "line" | "linearGradient" | "marker" | "mask" | "mesh"
      | "meshgradient" | "meshpatch" | "meshrow" | "metadata" | "mpath" | "path" | "pattern"
      | "polygon" | "polyline" | "radialGradient" | "rect" | "set" | "solidcolor" | "stop"
      | "switch" | "symbol" | "text" | "textPath" | "title" | "tspan" | "unknown" | "use" | "view"
  )
}

// https://www.w3.org/TR/mathml4/ (content elements excluded)
#[rustfmt::skip]
pub fn is_math_ml_tag(tag_name: &str) -> bool {
  matches!(
    tag_name,
    "annotation" | "annotation-xml" | "maction" | "maligngroup" | "malignmark" | "math"
      | "menclose" | "merror" | "mfenced" | "mfrac" | "mfraction" | "mglyph" | "mi" | "mlabeledtr"
      | "mlongdiv" | "mmultiscripts" | "mn" | "mo" | "mover" | "mpadded" | "mphantom"
      | "mprescripts" | "mrow" | "ms" | "mscarries" | "mscarry" | "msgroup" | "msline" | "mspace"
      | "msqrt" | "msrow" | "mstack" | "mstyle" | "msub" | "msubsup" | "msup" | "mtable" | "mtd"
      | "mtext" | "mtr" | "munder" | "munderover" | "none" | "semantics"
  )
}

// Mirrors `compiler-dom`'s `getNamespace`: resolves the namespace of `tag`
// from its parent element's tag and namespace.
// https://html.spec.whatwg.org/multipage/parsing.html#tree-construction
pub fn get_namespace(
  tag: &str,
  parent_tag: Option<&str>,
  parent_ns: i32,
  parent_is_html_annotation_xml: bool,
) -> i32 {
  let mut ns = parent_ns;
  if let Some(parent_tag) = parent_tag {
    if ns == 2 {
      if parent_tag == "annotation-xml" {
        if is_svg_tag(tag) {
          return 1;
        }
        if parent_is_html_annotation_xml {
          ns = 0;
        }
      } else if matches!(parent_tag, "mi" | "mo" | "mn" | "ms" | "mtext")
        && tag != "mglyph"
        && tag != "malignmark"
      {
        ns = 0;
      }
    } else if ns == 1 && matches!(parent_tag, "foreignObject" | "desc" | "title") {
      ns = 0;
    }
  }
  if ns == 0 {
    if is_svg_tag(tag) {
      return 1;
    }
    if is_math_ml_tag(tag) {
      return 2;
    }
  }
  ns
}

pub fn is_html_annotation_xml(node: &JSXElement) -> bool {
  matches!(&node.opening_element.name, JSXElementName::Identifier(name) if name.name == "annotation-xml")
    && node.opening_element.attributes.iter().any(|attr| {
      let JSXAttributeItem::Attribute(attr) = attr else {
        return false;
      };
      matches!(&attr.name, JSXAttributeName::Identifier(name) if name.name == "encoding")
        && matches!(&attr.value, Some(JSXAttributeValue::StringLiteral(value))
          if matches!(value.value.as_str(), Some("text/html" | "application/xhtml+xml")))
    })
}

pub fn is_jsx_component(node: &JSXElement) -> bool {
  match &node.opening_element.name {
    JSXElementName::Identifier(name) => name
      .name
      .as_str()
      .chars()
      .next()
      .is_some_and(|c| c.is_ascii_uppercase() || !c.is_ascii() || c == '_' || c == '$'),
    JSXElementName::NamespacedName(_) => false,
    _ => true,
  }
}

pub fn is_custom_element(node: &JSXElement) -> bool {
  match &node.opening_element.name {
    JSXElementName::Identifier(name) => {
      let tag_name = name.name.as_str();
      tag_name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase())
        && tag_name.contains("-")
    }
    _ => false,
  }
}

pub fn is_native_tag(tag: &str) -> bool {
  !tag.contains("-")
    && tag
      .chars()
      .next()
      .is_some_and(|c| !(c.is_ascii_uppercase() || !c.is_ascii() || c == '_' || c == '$'))
}

#[rustfmt::skip]
pub fn is_void_tag(tag_name: &str) -> bool {
  matches!(
    tag_name,
    "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param"
      | "source" | "track" | "wbr"
  )
}

// https://html.spec.whatwg.org/multipage/parsing.html#formatting
#[rustfmt::skip]
pub fn is_formatting_tag(tag_name: &str) -> bool {
  matches!(
    tag_name,
    "a" | "b" | "big" | "code" | "em" | "font" | "i" | "nobr" | "s" | "small" | "strike"
      | "strong" | "tt" | "u"
  )
}

// Elements that always require explicit closing tags due to HTML parsing rules.
// These include:
// - Formatting elements (a, b, i, etc.) - handled by FORMATTING_TAGS
// - Elements with special parsing rules
// - Scope boundary elements
#[rustfmt::skip]
pub fn is_always_close_tag(tag_name: &str) -> bool {
  matches!(
    tag_name,
    "title" | "style" | "script" | "noscript" | "template" | "object" | "table" | "button"
      | "textarea" | "select" | "iframe" | "fieldset" | "form" | "foreignObject" | "desc" | "mi"
      | "mo" | "mn" | "ms" | "mtext" | "annotation-xml"
  )
}

// Tags for which the HTML parser drops the first newline after the start tag.
// https://html.spec.whatwg.org/multipage/parsing.html#parsing-main-inbody
pub fn is_ignore_newline_tag(tag_name: &str) -> bool {
  matches!(tag_name, "pre" | "textarea")
}

#[rustfmt::skip]
pub fn is_built_in_directive(prop_name: &str) -> bool {
  matches!(
    prop_name,
    "bind" | "cloak" | "else-if" | "else" | "for" | "html" | "if" | "model" | "on" | "once"
      | "pre" | "show" | "slot" | "slots" | "text" | "memo"
  )
}

#[rustfmt::skip]
pub fn is_boolean_attr(prop_name: &str) -> bool {
  matches!(
    prop_name,
    "itemscope" | "allowfullscreen" | "formnovalidate" | "ismap" | "nomodule" | "novalidate"
      | "readonly" | "async" | "autofocus" | "autoplay" | "controls" | "default" | "defer"
      | "disabled" | "hidden" | "inert" | "loop" | "open" | "required" | "reversed" | "scoped"
      | "seamless" | "checked" | "muted" | "multiple" | "selected"
  )
}

// Boolean attributes whose name differs from their dom property; `setAttr`
// inspects the raw value before `setAttribute`.
#[rustfmt::skip]
pub fn is_special_boolean_attr(prop_name: &str) -> bool {
  matches!(
    prop_name,
    "itemscope" | "allowfullscreen" | "formnovalidate" | "ismap" | "nomodule" | "novalidate"
      | "readonly"
  )
}

// `isKnownHtmlAttr` upstream, generated from
// https://developer.mozilla.org/en-US/docs/Web/HTML/Attributes. The parser
// lowercases a name in the template string, so a camelCase spelling of one of
// these still lands on the real attribute (`tabIndex` -> `tabindex`).
#[rustfmt::skip]
pub fn is_known_html_attr(prop_name: &str) -> bool {
  matches!(
    prop_name,
    "accept" | "accept-charset" | "accesskey" | "action" | "align" | "allow" | "alt" | "async"
      | "autocapitalize" | "autocomplete" | "autofocus" | "autoplay" | "background" | "bgcolor"
      | "border" | "buffered" | "capture" | "challenge" | "charset" | "checked" | "cite" | "class"
      | "code" | "codebase" | "color" | "cols" | "colspan" | "content" | "contenteditable"
      | "contextmenu" | "controls" | "coords" | "crossorigin" | "csp" | "data" | "datetime"
      | "decoding" | "default" | "defer" | "dir" | "dirname" | "disabled" | "download"
      | "draggable" | "dropzone" | "enctype" | "enterkeyhint" | "for" | "form" | "formaction"
      | "formenctype" | "formmethod" | "formnovalidate" | "formtarget" | "headers" | "height"
      | "hidden" | "high" | "href" | "hreflang" | "http-equiv" | "icon" | "id" | "importance"
      | "inert" | "integrity" | "ismap" | "itemprop" | "keytype" | "kind" | "label" | "lang"
      | "language" | "loading" | "list" | "loop" | "low" | "manifest" | "max" | "maxlength"
      | "minlength" | "media" | "min" | "multiple" | "muted" | "name" | "novalidate" | "open"
      | "optimum" | "pattern" | "ping" | "placeholder" | "poster" | "preload" | "radiogroup"
      | "readonly" | "referrerpolicy" | "rel" | "required" | "reversed" | "rows" | "rowspan"
      | "sandbox" | "scope" | "scoped" | "selected" | "shape" | "size" | "sizes" | "slot" | "span"
      | "spellcheck" | "src" | "srcdoc" | "srclang" | "srcset" | "start" | "step" | "style"
      | "summary" | "tabindex" | "target" | "title" | "translate" | "type" | "usemap" | "value"
      | "width" | "wrap"
  )
}

// Same split as `@vue/shared`: `stringifyStatic` has to know whether an
// attribute name can survive an `innerHTML` round trip in the element's
// namespace.
static KNOWN_SVG_ATTRS: phf::Set<&'static str> = phf_set! {
  "xmlns", "accent-height", "accumulate", "additive", "alignment-baseline", "alphabetic",
  "amplitude", "arabic-form", "ascent", "attributeName", "attributeType", "azimuth",
  "baseFrequency", "baseline-shift", "baseProfile", "bbox", "begin", "bias", "by",
  "calcMode", "cap-height", "class", "clip", "clipPathUnits", "clip-path", "clip-rule",
  "color", "color-interpolation", "color-interpolation-filters", "color-profile",
  "color-rendering", "contentScriptType", "contentStyleType", "crossorigin", "cursor",
  "cx", "cy", "d", "decelerate", "descent", "diffuseConstant", "direction", "display",
  "divisor", "dominant-baseline", "dur", "dx", "dy", "edgeMode", "elevation",
  "enable-background", "end", "exponent", "fill", "fill-opacity", "fill-rule", "filter",
  "filterRes", "filterUnits", "flood-color", "flood-opacity", "font-family", "font-size",
  "font-size-adjust", "font-stretch", "font-style", "font-variant", "font-weight",
  "format", "from", "fr", "fx", "fy", "g1", "g2", "glyph-name",
  "glyph-orientation-horizontal", "glyph-orientation-vertical", "glyphRef",
  "gradientTransform", "gradientUnits", "hanging", "height", "href", "hreflang",
  "horiz-adv-x", "horiz-origin-x", "id", "ideographic", "image-rendering", "in", "in2",
  "intercept", "k", "k1", "k2", "k3", "k4", "kernelMatrix", "kernelUnitLength", "kerning",
  "keyPoints", "keySplines", "keyTimes", "lang", "lengthAdjust", "letter-spacing",
  "lighting-color", "limitingConeAngle", "local", "marker-end", "marker-mid",
  "marker-start", "markerHeight", "markerUnits", "markerWidth", "mask", "maskContentUnits",
  "maskUnits", "mathematical", "max", "media", "method", "min", "mode", "name",
  "numOctaves", "offset", "opacity", "operator", "order", "orient", "orientation",
  "origin", "overflow", "overline-position", "overline-thickness", "panose-1",
  "paint-order", "path", "pathLength", "patternContentUnits", "patternTransform",
  "patternUnits", "ping", "pointer-events", "points", "pointsAtX", "pointsAtY",
  "pointsAtZ", "preserveAlpha", "preserveAspectRatio", "primitiveUnits", "r", "radius",
  "referrerPolicy", "refX", "refY", "rel", "rendering-intent", "repeatCount", "repeatDur",
  "requiredExtensions", "requiredFeatures", "restart", "result", "rotate", "rx", "ry",
  "scale", "seed", "shape-rendering", "slope", "spacing", "specularConstant",
  "specularExponent", "speed", "spreadMethod", "startOffset", "stdDeviation", "stemh",
  "stemv", "stitchTiles", "stop-color", "stop-opacity", "strikethrough-position",
  "strikethrough-thickness", "string", "stroke", "stroke-dasharray", "stroke-dashoffset",
  "stroke-linecap", "stroke-linejoin", "stroke-miterlimit", "stroke-opacity",
  "stroke-width", "style", "surfaceScale", "systemLanguage", "tabindex", "tableValues",
  "target", "targetX", "targetY", "text-anchor", "text-decoration", "text-rendering",
  "textLength", "to", "transform", "transform-origin", "type", "u1", "u2",
  "underline-position", "underline-thickness", "unicode", "unicode-bidi", "unicode-range",
  "units-per-em", "v-alphabetic", "v-hanging", "v-ideographic", "v-mathematical", "values",
  "vector-effect", "version", "vert-adv-y", "vert-origin-x", "vert-origin-y", "viewBox",
  "viewTarget", "visibility", "width", "widths", "word-spacing", "writing-mode", "x",
  "x-height", "x1", "x2", "xChannelSelector", "xlink:actuate", "xlink:arcrole",
  "xlink:href", "xlink:role", "xlink:show", "xlink:title", "xlink:type", "xmlns:xlink",
  "xml:base", "xml:lang", "xml:space", "y", "y1", "y2", "yChannelSelector", "z",
  "zoomAndPan"
};
pub fn is_known_svg_attr(prop_name: &str) -> bool {
  KNOWN_SVG_ATTRS.contains(prop_name)
}

static KNOWN_MATHML_ATTRS: phf::Set<&'static str> = phf_set! {
  "accent", "accentunder", "actiontype", "align", "alignmentscope", "altimg",
  "altimg-height", "altimg-valign", "altimg-width", "alttext", "bevelled", "close",
  "columnsalign", "columnlines", "columnspan", "denomalign", "depth", "dir", "display",
  "displaystyle", "encoding", "equalcolumns", "equalrows", "fence", "fontstyle",
  "fontweight", "form", "frame", "framespacing", "groupalign", "height", "href", "id",
  "indentalign", "indentalignfirst", "indentalignlast", "indentshift", "indentshiftfirst",
  "indentshiftlast", "indextype", "justify", "largetop", "largeop", "lquote", "lspace",
  "mathbackground", "mathcolor", "mathsize", "mathvariant", "maxsize", "minlabelspacing",
  "mode", "other", "overflow", "position", "rowalign", "rowlines", "rowspan", "rquote",
  "rspace", "scriptlevel", "scriptminsize", "scriptsizemultiplier", "selection",
  "separator", "separators", "shift", "side", "src", "stackalign", "stretchy",
  "subscriptshift", "superscriptshift", "symmetric", "voffset", "width", "widths",
  "xlink:href", "xlink:show", "xlink:type", "xmlns"
};
pub fn is_known_mathml_attr(prop_name: &str) -> bool {
  KNOWN_MATHML_ATTRS.contains(prop_name)
}

pub fn is_simple_identifier(s: &str) -> bool {
  if s.is_empty() {
    return false;
  }
  let first = s.chars().next().unwrap();
  if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
    return false;
  }
  for c in s.chars().skip(1) {
    if !(c.is_ascii_alphanumeric()
      || c == '_'
      || c == '$'
      || (c as u32 >= 0x00A0 && c as u32 <= 0xFFFF))
    {
      return false;
    }
  }
  true
}

#[rustfmt::skip]
pub fn is_delegated_event(event: &str) -> bool {
  matches!(
    event,
    "beforeinput" | "click" | "dblclick" | "contextmenu" | "focusin" | "focusout" | "input"
      | "keydown" | "keyup" | "mousedown" | "mousemove" | "mouseout" | "mouseover" | "mouseup"
      | "pointerdown" | "pointermove" | "pointerout" | "pointerover" | "pointerup" | "touchend"
      | "touchmove" | "touchstart"
  )
}

pub fn is_event_option_modifier(modifier: &str) -> bool {
  matches!(modifier, "passive" | "once" | "capture")
}

pub fn is_non_key_modifier(modifier: &str) -> bool {
  matches!(
    modifier,
    // event propagation management
    "stop" | "prevent" | "self" |
    // system modifiers + exact
    "ctrl" | "shift" | "alt" | "meta" | "exact" |
    // mouse
    "middle"
  )
}

// left & right could be mouse or key modifiers based on event type
pub fn maybe_key_modifier(modifier: &str) -> bool {
  matches!(modifier, "left" | "right")
}

pub fn is_keyboard_event(key: &str) -> bool {
  matches!(key, "keyup" | "keydown" | "keypress")
}

#[rustfmt::skip]
pub fn is_reserved_prop(name: &str) -> bool {
  matches!(
    name,
    "" | "key" | "ref" | "ref_for" | "ref_key" | "onVnodeBeforeMount" | "onVnodeMounted"
      | "onVnodeBeforeUpdate" | "onVnodeUpdated" | "onVnodeBeforeUnmount" | "onVnodeUnmounted"
  )
}

pub fn is_event(mut s: &str) -> bool {
  if s.starts_with("\"") {
    s = &s[1..];
  }
  s.starts_with("on")
    && s
      .chars()
      .nth(2)
      .map(|c| c.is_ascii_uppercase())
      .unwrap_or(false)
}

// vdom's `isNativeOn` (`/^on[a-z]/`): native event properties like `onclick`
// that are set by value (dom property or attribute) rather than through
// `addEventListener`.
pub fn is_native_on(s: &str) -> bool {
  s.starts_with("on")
    && s
      .as_bytes()
      .get(2)
      .map(|c| c.is_ascii_lowercase())
      .unwrap_or(false)
}

pub fn get_directive_name(s: &str) -> &str {
  if is_event(s) {
    "on"
  } else if let Some(name) = s.strip_prefix("v-") {
    name
  } else {
    "bind"
  }
}

// Checks if the input `node` is a reference to a bound variable.
//
// Copied from https://github.com/babel/babel/blob/main/packages/babel-types/src/validators/isReferenced.ts
//
// @param node - The node to check.
// @param parent - The parent node of the input `node`.
// @param grandparent - The grandparent node of the input `node`.
// @returns True if the input `node` is a reference to a bound variable, false otherwise.
fn is_referenced(node: &IdentifierReference, parent: AstKind) -> bool {
  match parent {
    // yes: PARENT[NODE]
    // yes: NODE.child
    // no: parent.NODE
    AstKind::StaticMemberExpression(parent) => parent.object.span() == node.span,

    AstKind::ComputedMemberExpression(parent) => {
      if parent.expression.span().eq(&node.span) {
        true
      } else {
        parent.object.span() == node.span
      }
    }

    AstKind::JSXMemberExpression(parent) => parent.object.span() == node.span,

    // no: let NODE = init;
    // yes: let id = NODE;
    AstKind::VariableDeclarator(parent) => parent
      .init
      .as_ref()
      .map(|init| init.span().eq(&node.span))
      .unwrap_or(false),

    // yes: () => NODE
    // no: (NODE) => {}
    AstKind::ArrowFunctionExpression(parent) => parent.body.span().eq(&node.span),

    // no: class { #NODE; }
    // no: class { get #NODE() {} }
    // no: class { #NODE() {} }
    // no: class { fn() { return this.#NODE; } }
    AstKind::PrivateIdentifier(_)
    | AstKind::PrivateInExpression(_)
    | AstKind::PrivateFieldExpression(_) => false,

    // no: class { NODE() {} }
    // yes: class { [NODE]() {} }
    // no: class { foo(NODE) {} }
    AstKind::MethodDefinition(parent) => {
      parent.key.span().eq(&node.span) && parent.key.is_computed()
    }

    // yes: { [NODE]: "" }
    // no: { NODE: "" }
    // depends: { NODE }
    // depends: { key: NODE }
    AstKind::ObjectProperty(_) => true,
    // no: class { NODE = value; }
    // yes: class { [NODE] = value; }
    // yes: class { key = NODE; }
    AstKind::PropertyDefinition(parent) if parent.key.span().eq(&node.span) => {
      parent.key.is_computed()
    }
    AstKind::AccessorProperty(parent) => parent.key.span() != node.span,

    // no: class NODE {}
    // yes: class Foo extends NODE {}
    AstKind::Class(parent) => {
      if let Some(heritage) = &parent.heritage {
        heritage.expression.span().eq(&node.span)
      } else {
        false
      }
    }

    // yes: left = NODE;
    // yes: NODE = right;
    AstKind::AssignmentExpression(_) => {
      // babel's isReferenced check returns false for ids being assigned to, so we
      // need to cover those cases here
      // parent.right.span().eq(&node.span)
      true
    }

    // yes: [NODE = foo] = [];
    // yes: [foo = NODE] = [];
    AstKind::AssignmentPattern(_) => true,

    // no: NODE: for (;;) {}
    AstKind::LabeledStatement(_) => false,

    // no: try {} catch (NODE) {}
    AstKind::CatchClause(_) => false,

    // no: function foo(...NODE) {}
    AstKind::BindingRestElement(_) => false,

    // no: break;
    // no: continue;
    AstKind::BreakStatement(_) | AstKind::ContinueStatement(_) => false,

    // no: function NODE() {}
    // no: function foo(NODE) {}
    AstKind::Function(_) | AstKind::FunctionBody(_) => false,

    // no: export NODE from "foo";
    // no: export * as NODE from "foo";
    //
    // don't support in oxc
    // case 'ExportDefaultSpecifier':
    AstKind::ExportAllDeclaration(_) | AstKind::ExportDefaultDeclaration(_) => false,

    // no: export { foo as NODE };
    // yes: export { NODE as foo };
    // no: export { NODE as foo } from "foo";
    AstKind::ExportSpecifier(parent) => parent.local.span().eq(&node.span),

    // no: import NODE from "foo";
    // no: import * as NODE from "foo";
    // no: import { NODE as foo } from "foo";
    // no: import { foo as NODE } from "foo";
    // no: import NODE from "bar";
    AstKind::ImportDefaultSpecifier(_)
    | AstKind::ImportNamespaceSpecifier(_)
    | AstKind::ImportSpecifier(_) => false,

    // no: import "foo" assert { NODE: "json" }
    AstKind::ImportAttribute(_) => false,

    // no: <div NODE="foo" />
    // no: <div foo:NODE="foo" />
    AstKind::JSXAttribute(_) | AstKind::JSXNamespacedName(_) => false,

    // no: [NODE] = [];
    // no: ({ NODE }) = [];
    AstKind::ObjectPattern(_) | AstKind::ArrayPattern(_) => false,

    // no: new.NODE
    // no: NODE.target
    AstKind::ImportMeta(_) | AstKind::NewTarget(_) => false,

    // yes: enum X { Foo = NODE }
    // no: enum X { NODE }
    AstKind::TSEnumMember(parent) => !parent.id.span().eq(&node.span),

    // yes: { [NODE]: value }
    // no: { NODE: value }
    AstKind::TSPropertySignature(parent) if parent.key.span().eq(&node.span) => {
      parent.key.is_computed()
    }
    _ => true,
  }
}

pub fn is_referenced_identifier<'a>(id: &IdentifierReference, parent: Option<AstKind<'a>>) -> bool {
  let Some(parent) = parent else { return true };

  // is a special keyword but parsed as identifier
  if id.name.eq("arguments") {
    return false;
  }

  is_referenced(id, parent)
}

pub fn is_slots_component(name: &str) -> bool {
  name.starts_with("slots.") || name.starts_with("$slots.") || name.starts_with("this.$slots.")
}

pub fn is_slots_expression(exp: &Expression) -> Option<bool> {
  match exp.get_inner_expression() {
    Expression::ObjectExpression(_)
    | Expression::FunctionExpression(_)
    | Expression::ArrowFunctionExpression(_) => Some(false),
    Expression::Identifier(_) => Some(true),
    Expression::StaticMemberExpression(exp)
      if matches!(exp.object, Expression::ThisExpression(_)) && exp.property.name == "$slots" =>
    {
      Some(true)
    }
    Expression::LogicalExpression(exp) => {
      if let Some(result) = is_slots_expression(&exp.right)
        && !result
      {
        // prevent render false text (e.g., `createVNode(Comp, null, false)`)
        Some(true)
      } else {
        None
      }
    }
    Expression::ConditionalExpression(exp) => {
      if let Some(result) = is_slots_expression(&exp.consequent)
        && !result
      {
        Some(true)
      } else if let Some(result) = is_slots_expression(&exp.alternate)
        && !result
      {
        Some(true)
      } else {
        None
      }
    }
    _ => None,
  }
}
