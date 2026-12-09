#[cfg(feature = "napi")]
use common::error::{CompilerDiagnostic, create_compiler_diagnostic};
pub use common::options::TransformOptions;
use napi::{
  Either, Env,
  bindgen_prelude::{Function, Object},
};
use napi_derive::napi;
use oxc_codegen::{Codegen, CodegenReturn};
use oxc_diagnostics::OxcDiagnostic;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::{SourceType, Span};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::options::Hmr;

use crate::transform::Transform;

// The pipeline makes roughly 3500 heap allocations per 5KB of JSX, nearly all
// of them short-lived `Vec`/`String`/`Box` churn in the transform and codegen
// passes. Against the platform malloc that is the single largest cost centre in
// the profile (~29% of total run time), and mimalloc removes about three
// quarters of it: ~22% end-to-end on vapor, ~15% on vdom, at slightly lower
// peak RSS. It also leaves the AST arena (`oxc_allocator`) untouched, since that
// never reaches the global allocator.
//
// Skipped on wasm (no mimalloc backend) and on linux-gnu (the release build for
// that target uses a GCC 4.8 cross toolchain, which `libmimalloc-sys` cannot
// compile — see `Cargo.toml`).
#[cfg(not(any(target_family = "wasm", all(target_os = "linux", target_env = "gnu"))))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod hmr_or_ssr;
mod transform;

#[cfg_attr(feature = "napi", napi(object))]
#[derive(Default)]
pub struct CompilerOptions {
  pub on_error: Option<Function<'static, Object<'static>, ()>>,
  pub on_warn: Option<Function<'static, Object<'static>, ()>>,
  /// Generate source map?
  /// @default false
  pub source_map: Option<bool>,
  /// Filename for source map generation.
  /// Also used for self-recursive reference in templates
  /// @default 'index.jsx'
  pub filename: Option<String>,
  /// Root directory used to make the filename relative during SSR transforms.
  pub root: Option<String>,
  /// Transform JSX for Vapor Mode.
  /// @default false
  pub vapor: Option<bool>,
  /// Enabled HMR support.
  /// - `true`/`false`: a boolean to simply enable/disable HMR. When `true`, HMR
  ///   is enabled with default configuration.
  /// - `Hmr`: an object to enable HMR with custom configuration.
  /// @default false
  pub hmr: Option<Either<bool, Hmr>>,
  /// Enabled SSR support.
  /// @default false
  pub ssr: Option<bool>,
  /// Whether to enable compiler optimizations, including:
  /// - **Slots**: Detect if slots are stable for more efficient updates.
  /// - **Cache**: Cache event handler to avoid recreating closures on each render.
  /// - **Block**: Enable block tree optimizations.
  ///
  /// Note: this option is only used in Virtual DOM mode.
  /// @default true
  pub optimize: Option<bool>,
  /// Customize where to import runtime helpers from vue-jsx.
  /// If not specified, defaults to the virtual module path (e.g., `/vue-jsx/vapor`).
  pub runtime_module_name: Option<String>,
  /// Whether to merge props when using JSXSpreadAttribute.
  /// - `true`: Use Vue's `mergeProps` behavior
  ///   - Event listeners (`onXxx`) are merged into an array
  ///   - `class` and `style` are normalized and merged
  ///   - Other props are overridden by later values
  /// - `false`: later props override earlier ones (like object spread)
  /// @default true
  pub merge_props: Option<bool>,
}

#[cfg(feature = "napi")]
#[napi(object)]
pub struct TransformReturn {
  pub code: String,
  pub map: Option<String>,
  pub errors: Vec<CompilerDiagnostic>,
  pub warnings: Vec<CompilerDiagnostic>,
}

#[cfg(feature = "napi")]
#[napi]
pub fn _transform(env: Env, source: String, options: Option<CompilerOptions>) -> TransformReturn {
  let options = options.unwrap_or_default();
  let ssr = options.ssr.unwrap_or(false);
  let source = source.as_str();
  let filename = options.filename.unwrap_or("index.jsx".to_string());
  let root = options.root.unwrap_or_default();
  let filename = &if ssr {
    let filename = filename.replace('\\', "/");
    Path::new(&filename)
      .strip_prefix(root.replace('\\', "/"))
      .map(|path| path.to_string_lossy().into_owned())
      .unwrap_or(filename)
  } else {
    filename
  };
  let errors: Rc<RefCell<Vec<CompilerDiagnostic>>> = Rc::new(RefCell::new(Vec::new()));
  let warnings: Rc<RefCell<Vec<CompilerDiagnostic>>> = Rc::new(RefCell::new(Vec::new()));
  let CodegenReturn { code, map, .. } = transform(
    &source,
    Some(TransformOptions {
      filename,
      source_map: options.source_map.unwrap_or(false),
      vapor: options.vapor.unwrap_or(false),
      hmr: options.hmr.unwrap_or(Either::A(false)),
      ssr,
      optimize: options.optimize.unwrap_or(true),
      runtime_module_name: options.runtime_module_name,
      merge_props: options.merge_props.unwrap_or(true),
      on_error: {
        let errors = Rc::clone(&errors);
        let user_on_error = options.on_error;
        Box::new(move |message: String, span: Span| {
          errors.borrow_mut().push(CompilerDiagnostic::new(
            &message, filename, source, span.start,
          ));
          if let Some(on_error) = &user_on_error {
            let compiler_error =
              create_compiler_diagnostic(&env, message, filename, source, span.start).unwrap();
            on_error.call(compiler_error).unwrap();
          }
        }) as Box<dyn Fn(String, Span)>
      },
      on_warn: {
        let warnings = Rc::clone(&warnings);
        let user_on_warn = options.on_warn;
        Box::new(move |message: String, span: Span| {
          warnings.borrow_mut().push(CompilerDiagnostic::new(
            &message, filename, source, span.start,
          ));
          if let Some(on_warn) = &user_on_warn {
            let warning =
              create_compiler_diagnostic(&env, message, filename, source, span.start).unwrap();
            on_warn.call(warning).unwrap();
          }
        }) as Box<dyn Fn(String, Span)>
      },
      ..Default::default()
    }),
  );
  TransformReturn {
    code,
    map: map.map(|m| m.to_json_string()),
    errors: errors.borrow().clone(),
    warnings: warnings.borrow().clone(),
  }
}

pub fn transform<'a>(source: &'a str, options: Option<TransformOptions<'a>>) -> CodegenReturn<'a> {
  use oxc_codegen::CodegenOptions;
  let options = options.unwrap_or_default();
  *options.source_text.borrow_mut() = source;
  *options.source_type.borrow_mut() = {
    if let Some(ext) = Path::new(options.filename)
      .extension()
      .and_then(std::ffi::OsStr::to_str)
      && let Some(ext) = ext.split("?").next()
    {
      SourceType::from_extension(ext).unwrap()
    } else {
      SourceType::from_path(options.filename).unwrap()
    }
  };
  let parser_return = Parser::new(
    unsafe { &*(&options.allocator as *const _) },
    source,
    *options.source_type.borrow(),
  )
  .parse();
  for error in &parser_return.diagnostics {
    options.on_error.as_ref()(error.message.to_string(), diagnostic_span(error));
  }
  let mut program = parser_return.program;
  if !parser_return.fatal_error {
    let program_ptr = &program as *const _;
    let semantic_return = SemanticBuilder::new()
      .with_build_nodes(true)
      .with_check_syntax_error(true)
      .build(unsafe { &*program_ptr });
    for error in &semantic_return.diagnostics {
      options.on_error.as_ref()(error.message.to_string(), diagnostic_span(error));
    }
    *options.semantic.borrow_mut() = semantic_return.semantic;
    Transform::new(unsafe { &*(&options as *const _) }).visit(&mut program);
  }
  Codegen::new()
    .with_options(CodegenOptions {
      source_map_path: if options.source_map {
        Some(PathBuf::from(&options.filename))
      } else {
        None
      },
      ..CodegenOptions::default()
    })
    .build(&program)
}

fn diagnostic_span(diagnostic: &OxcDiagnostic) -> Span {
  diagnostic
    .labels
    .first()
    .map(|label| Span::new(label.offset() as u32, (label.offset() + label.len()) as u32))
    .unwrap_or_default()
}
