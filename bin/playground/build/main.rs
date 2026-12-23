//! Build script for the S3 Playground frontend.
mod frontend;
mod helpers;
mod utils;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::var_os("KANLO_WASM_CHILD").is_some() {
        return Ok(());
    }

    frontend::build_frontend()?;
    Ok(())
}
