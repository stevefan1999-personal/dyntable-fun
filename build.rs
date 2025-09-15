use std::env;

use miette::IntoDiagnostic;

fn main() -> miette::Result<()> {
    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    cbindgen::Builder::new()
        .with_config(cbindgen::Config::from_file("cbindgen.toml").unwrap())
        .with_crate(crate_dir)
        .generate()
        .into_diagnostic()?
        .write_to_file("bindings.h");
    Ok(())
}
