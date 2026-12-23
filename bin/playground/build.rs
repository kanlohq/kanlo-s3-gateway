//! Build script for the Kanlo web app, handling standalone WASM builds and CSS generation.
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Prints a build message only when `KANLO_BUILD_VERBOSE` is set (KL Rule 99).
fn info(message: &str) {
    if std::env::var_os("KANLO_BUILD_VERBOSE").is_some() {
        println!("cargo:warning={message}");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=src/");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=style/app.css");

    // The root Kanlo build owns the complete WASM/package pipeline.
    // Its nested Cargo invocation sets KANLO_WASM_CHILD=1.
    if std::env::var_os("KANLO_WASM_CHILD").is_some() {
        info("running as WASM child; root build owns pkg generation");
        return Ok(());
    }

    // Standalone WASM builds are opt-in to avoid duplicate builds
    // when this crate is compiled as part of the Kanlo workspace.
    if std::env::var_os("KANLO_STANDALONE_WASM_BUILD").is_none() {
        info("standalone WASM build disabled; root build owns WASM generation");
        return Ok(());
    }

    let crate_root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let pkg_name = std::env::var("CARGO_PKG_NAME").unwrap_or_else(|_| "kanlo-s3-playground".into());
    let child_target = crate_root.join("target-wasm");
    let out_dir = crate_root.join("target/site/pkg");

    info("building standalone kanlo-s3-playground WASM");

    build_wasm_child(&crate_root, &child_target, &pkg_name)?;

    let release_dir = child_target.join("wasm32-unknown-unknown/release");
    let wasm_path = find_wasm_artifact(&release_dir)
        .ok_or_else(|| format!("wasm artifact not found in {}", release_dir.display()))?;

    match try_programmatic_wasm_bindgen(&wasm_path, &out_dir) {
        Ok(()) => info(&format!(
            "programmatic wasm-bindgen generated pkg at {}",
            out_dir.display()
        )),
        Err(e) => {
            info(&format!("programmatic wasm-bindgen failed: {e}"));
            fallback_wasm_bindgen(&wasm_path, &out_dir)?;
        }
    }
    brotli_compress_wasm_pkg(&out_dir)?;

    build_tailwind_css(&crate_root, &out_dir)
}

fn brotli_compress_wasm_pkg(out_dir: &Path) -> Result<(), Box<dyn Error>> {
    use std::io::{ErrorKind, Write};

    std::fs::create_dir_all(out_dir)?;
    for entry in std::fs::read_dir(out_dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "wasm") {
            let contents = match std::fs::read(&path) {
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
            let unchanged = std::fs::read(&compressed_path)
                .is_ok_and(|existing| existing.as_slice() == compressed.as_slice());
            if !unchanged {
                let temp_path =
                    compressed_path.with_extension(format!("br.{}.tmp", std::process::id()));
                std::fs::write(&temp_path, compressed)
                    .map_err(|e| format!("failed to write {}: {e}", temp_path.display()))?;
                std::fs::rename(&temp_path, &compressed_path).map_err(|e| {
                    format!(
                        "failed to replace {} with compressed artifact: {e}",
                        compressed_path.display()
                    )
                })?;
            }
            match std::fs::remove_file(&path) {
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

fn build_wasm_child(
    crate_root: &Path,
    child_target: &Path,
    pkg_name: &str,
) -> Result<(), Box<dyn Error>> {
    let status = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .arg("--features")
        .arg("hydrate")
        .arg("--manifest-path")
        .arg(crate_root.join("Cargo.toml"))
        .arg("--package")
        .arg(pkg_name)
        .env("CARGO_TARGET_DIR", child_target)
        .env("KANLO_WASM_CHILD", "1")
        .status()
        .map_err(|e| format!("failed to spawn cargo wasm build: {e}"))?;

    if !status.success() {
        return Err(format!("wasm child build failed: {status}").into());
    }

    Ok(())
}

fn try_programmatic_wasm_bindgen(wasm_path: &Path, out_dir: &Path) -> Result<(), String> {
    use wasm_bindgen_cli_support::Bindgen;

    std::fs::create_dir_all(out_dir).map_err(|e| format!("failed to create out dir: {e}"))?;

    let mut bindgen = Bindgen::new();
    bindgen.input_path(wasm_path);
    bindgen
        .web(true)
        .map_err(|e| format!("bindgen.web failed: {e}"))?;
    bindgen
        .generate(out_dir)
        .map_err(|e| format!("bindgen.generate failed: {e}"))
}

fn fallback_wasm_bindgen(wasm_path: &Path, out_dir: &Path) -> Result<(), Box<dyn Error>> {
    if which::which("wasm-bindgen").is_ok() {
        let status = Command::new("wasm-bindgen")
            .arg(wasm_path.as_os_str())
            .arg("--out-dir")
            .arg(out_dir)
            .arg("--target")
            .arg("web")
            .status();

        if let Ok(status) = status
            && status.success()
        {
            info(&format!(
                "wasm-bindgen generated pkg at {}",
                out_dir.display()
            ));
            return Ok(());
        }

        info("wasm-bindgen CLI failed; trying wasm-pack");
    }

    if which::which("wasm-pack").is_ok() {
        let status = Command::new("wasm-pack")
            .arg("build")
            .arg("--target")
            .arg("web")
            .arg("--out-dir")
            .arg(out_dir)
            .status();

        if let Ok(status) = status
            && status.success()
        {
            info(&format!("wasm-pack generated pkg at {}", out_dir.display()));
            return Ok(());
        }
    }

    Err("no wasm tool succeeded; pkg missing".into())
}

fn find_wasm_artifact(dir: &Path) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }

    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "wasm"))
        .collect();

    entries.sort_by_key(|path| {
        std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    });

    entries.pop()
}

fn build_tailwind_css(crate_root: &Path, out_dir: &Path) -> Result<(), Box<dyn Error>> {
    let input = crate_root.join("style/app.css");
    let output = out_dir.join("kanlo.css");

    if !input.exists() {
        return Err(format!("tailwind input not found at {}", input.display()).into());
    }

    let status = Command::new("tailwindcss")
        .arg("-i")
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .arg("--minify")
        .status()
        .map_err(|e| format!("failed to run tailwindcss, is it installed and in PATH? ({e})"))?;

    if !status.success() {
        return Err(format!("tailwindcss build failed: {status}").into());
    }

    Ok(())
}
