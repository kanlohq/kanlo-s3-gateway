//! Shared build step for the embedded frontends (WASM bundle, CSS and assets).
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    helpers,
    utils::{
        brotli_compress_wasm_pkg, build_tailwind_css, find_wasm_artifact, generate_wasm_pkg,
        strip_inherited_rustflags,
    },
};

/// Entries of the child frontend that trigger a rebuild when they change.
const WATCHED_ENTRIES: [&str; 5] = ["src", "style", "assets", "build", "Cargo.toml"];

/// Builds the Kanlo S3 Playground frontend and generates
/// `generated_kanlo-s3-playground_pkg.rs`, which embeds its pkg and assets directories as
/// `KANLO_S3_PLAYGROUND_PKG_DIR` and `KANLO_S3_PLAYGROUND_ASSETS_DIR`.
///
/// # Errors
///
/// Returns an error if the WASM build, pkg generation, Tailwind build or any
/// file system operation fails.
pub(crate) fn build_frontend() -> Result<(), Box<dyn Error>> {
    let package = format!("kanlo-s3-playground");
    let relative_root = ".";

    for entry in WATCHED_ENTRIES {
        helpers::rerun_if_changed(&format!("{relative_root}/{entry}"));
    }

    let crate_root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let frontend_root = crate_root.join(relative_root);
    let frontend_pkg = frontend_root.join("target/site/pkg");
    let frontend_assets = frontend_root.join("assets");
    let child_target = frontend_root.join("target-wasm");
    let manifest = frontend_root.join("Cargo.toml");

    helpers::info(&format!("building {package} WASM"));

    let mut cmd = Command::new("cargo");
    cmd.arg("build")
        .arg("--release")
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .arg("--features")
        .arg("hydrate")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--package")
        .arg(&package);
    cmd.env("CARGO_TARGET_DIR", &child_target);
    cmd.env("KANLO_WASM_CHILD", "1");
    strip_inherited_rustflags(&mut cmd);

    let status = cmd
        .status()
        .map_err(|e| format!("failed to spawn cargo for {package} WASM: {e}"))?;
    if !status.success() {
        return Err(format!("failed to build {package} WASM: {status}").into());
    }
    helpers::info(&format!(
        "{package} WASM built; generating pkg at {}",
        frontend_pkg.display()
    ));

    let wasm_dir = child_target.join("wasm32-unknown-unknown/release");
    let wasm_path = find_wasm_artifact(&wasm_dir).ok_or_else(|| {
        format!(
            "{package} WASM artifact not found in {}",
            wasm_dir.display()
        )
    })?;
    helpers::info(&format!(
        "found {package} WASM artifact at {}",
        wasm_path.display()
    ));

    generate_wasm_pkg(&wasm_path, &frontend_pkg)
        .map_err(|e| format!("failed to generate {package} WASM pkg: {e}"))?;
    brotli_compress_wasm_pkg(&frontend_pkg)
        .map_err(|e| format!("failed to Brotli-compress {package} WASM pkg: {e}"))?;
    helpers::info(&format!(
        "{package} pkg generated at {}",
        frontend_pkg.display()
    ));

    // Generate Tailwind CSS into the pkg directory.
    build_tailwind_css(&frontend_root, &frontend_pkg)?;

    write_embed_file(&frontend_pkg, &frontend_assets)
}

/// Writes `generated_<name>_pkg.rs`, which embeds the pkg and assets directories.
fn write_embed_file(frontend_pkg: &Path, frontend_assets: &Path) -> Result<(), Box<dyn Error>> {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR")?);
    let gen_path = out_dir.join(format!("generated_kanlo-s3-playground_pkg.rs"));
    let prefix = "KANLO_S3_PLAYGROUND";

    let pkg_abs = fs::canonicalize(frontend_pkg)
        .map_err(|e| format!("failed to canonicalize frontend pkg path: {e}"))?;

    fs::create_dir_all(frontend_assets)
        .map_err(|e| format!("failed to create frontend assets dir: {e}"))?;
    let assets_abs = fs::canonicalize(frontend_assets)
        .map_err(|e| format!("failed to canonicalize frontend assets path: {e}"))?;

    let contents = format!(
        "pub(crate) static {prefix}_PKG_DIR: ::include_dir::Dir = \
         ::include_dir::include_dir!(\"{}\");\n\
         pub(crate) static {prefix}_ASSETS_DIR: ::include_dir::Dir = \
         ::include_dir::include_dir!(\"{}\");\n",
        pkg_abs.display(),
        assets_abs.display()
    );

    fs::write(&gen_path, contents)
        .map_err(|e| format!("failed to write {}: {e}", gen_path.display()))?;
    Ok(())
}
