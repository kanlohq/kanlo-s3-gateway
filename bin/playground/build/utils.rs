//! Helpers shared by the frontend build steps (WASM artifacts, bindgen, Tailwind).
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::helpers;

/// Returns the most recently modified `.wasm` file in `dir`, if any.
pub(crate) fn find_wasm_artifact(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "wasm"))
        .max_by_key(|path| {
            fs::metadata(path)
                .and_then(|metadata| metadata.modified())
                .ok()
        })
}

/// Generates the `wasm-bindgen` JS glue and optimized WASM into `out_dir`.
pub(crate) fn generate_wasm_pkg(wasm_path: &Path, out_dir: &Path) -> Result<(), String> {
    use wasm_bindgen_cli_support::Bindgen;

    fs::create_dir_all(out_dir).map_err(|e| format!("failed to create pkg directory: {e}"))?;

    let mut bindgen = Bindgen::new();
    bindgen.input_path(wasm_path);
    bindgen
        .web(true)
        .map_err(|e| format!("bindgen.web failed: {e}"))?;
    bindgen
        .generate(out_dir)
        .map_err(|e| format!("bindgen.generate failed: {e}"))?;

    Ok(())
}

/// Replaces generated `.wasm` files with Brotli-compressed `.wasm.br` files.
pub(crate) fn brotli_compress_wasm_pkg(out_dir: &Path) -> Result<(), Box<dyn Error>> {
    use std::io::{ErrorKind, Write};

    fs::create_dir_all(out_dir)?;
    for entry in fs::read_dir(out_dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "wasm") {
            let contents = match fs::read(&path) {
                Ok(contents) => contents,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(format!("failed to read {}: {error}", path.display()).into());
                }
            };
            let mut compressed = Vec::new();
            {
                let mut writer = brotli::CompressorWriter::new(&mut compressed, 4096, 11, 22);
                writer.write_all(&contents)?;
            }

            let mut compressed_path = path.as_os_str().to_owned();
            compressed_path.push(".br");
            let compressed_path = PathBuf::from(compressed_path);
            let unchanged = fs::read(&compressed_path)
                .is_ok_and(|existing| existing.as_slice() == compressed.as_slice());
            if !unchanged {
                let temp_path =
                    compressed_path.with_extension(format!("br.{}.tmp", std::process::id()));
                fs::write(&temp_path, compressed)
                    .map_err(|e| format!("failed to write {}: {e}", temp_path.display()))?;
                fs::rename(&temp_path, &compressed_path).map_err(|e| {
                    format!(
                        "failed to replace {} with compressed artifact: {e}",
                        compressed_path.display()
                    )
                })?;
            }
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("failed to remove {}: {error}", path.display()).into());
                }
            }
        }
    }

    Ok(())
}

/// Builds the minified Tailwind CSS into `out_dir/kanlo.css`.
///
/// Skips the build when the input file does not exist or the `tailwindcss`
/// binary is not in `PATH`.
///
/// # Errors
///
/// Returns an error if `tailwindcss` cannot be spawned or exits with a failure status.
pub(crate) fn build_tailwind_css(crate_root: &Path, out_dir: &Path) -> Result<(), Box<dyn Error>> {
    let input = crate_root.join("style/app.css");
    let output = out_dir.join("kanlo.css");

    if !input.exists() {
        helpers::info(&format!(
            "tailwind input not found at {}, skipping CSS build",
            input.display()
        ));
        return Ok(());
    }

    if which::which("tailwindcss").is_err() {
        helpers::warning("tailwindcss binary not found in PATH, skipping CSS build");
        return Ok(());
    }

    let status = Command::new("tailwindcss")
        .arg("-i")
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .arg("--minify")
        .status()
        .map_err(|e| format!("failed to spawn tailwindcss: {e}"))?;
    if !status.success() {
        return Err(format!("tailwindcss build failed: {status}").into());
    }

    helpers::info(&format!("tailwind CSS generated at {}", output.display()));
    Ok(())
}

/// Env vars that carry instrumentation flags from `cargo llvm-cov` (via the
/// parent's `RUSTFLAGS` / `CARGO_ENCODED_RUSTFLAGS`) into child builds.
/// `wasm32-unknown-unknown` has no profiler runtime, so they must not leak.
const INHERITED_RUSTFLAGS_VARS: &[&str] = &[
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_BUILD_RUSTFLAGS",
];

/// Clears inherited rustflags so the WASM child build is never instrumented.
pub(crate) fn strip_inherited_rustflags(cmd: &mut Command) -> &mut Command {
    for var in INHERITED_RUSTFLAGS_VARS {
        cmd.env_remove(var);
    }
    cmd
}
