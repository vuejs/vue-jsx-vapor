use std::env;

fn main() {
  // napi writes a crate's type defs only while that crate is compiled, and asks
  // for a rebuild through `NAPI_FORCE_BUILD_<CRATE>` / `NAPI_TYPE_DEF_TMP_FOLDER`
  // — triggers only a build script can declare, which `napi_build::setup()` does
  // for the root crate. Without this, `common`'s types (`CompilerDiagnostic`,
  // `Hmr`, `ErrorCodes`) go missing from the d.ts and the loader's exports.
  let name = env::var("CARGO_PKG_NAME").expect("CARGO_PKG_NAME is not set");
  println!(
    "cargo:rerun-if-env-changed=NAPI_FORCE_BUILD_{}",
    name.to_uppercase().replace('-', "_")
  );
  println!("cargo:rerun-if-env-changed=NAPI_TYPE_DEF_TMP_FOLDER");
}
