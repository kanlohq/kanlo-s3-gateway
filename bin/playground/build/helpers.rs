//! Helpers for emitting Cargo build script directives.

/// Name of the environment variable that enables informational build output.
const VERBOSE_ENV: &str = "KANLO_BUILD_VERBOSE";

/// Writes one raw directive line to Cargo.
#[expect(
    clippy::print_stdout,
    reason = "KL Rule 14: Cargo directives on stdout are the documented build script interface"
)]
fn emit(line: &str) {
    println!("{line}");
}

/// Tells Cargo to rerun the build script when `path` changes.
pub(crate) fn rerun_if_changed(path: &str) {
    emit(&format!("cargo:rerun-if-changed={path}"));
}

/// Emits a warning that requires action from the developer.
pub(crate) fn warning(message: &str) {
    emit(&format!("cargo:warning={message}"));
}

/// Emits an informational message, only when `KANLO_BUILD_VERBOSE` is set.
pub(crate) fn info(message: &str) {
    if std::env::var_os(VERBOSE_ENV).is_some() {
        warning(message);
    }
}
