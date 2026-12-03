//! Build tasks that cargo alone does not do. Run as `cargo xtask <task>` (alias in .cargo/config.toml).

mod scenes;
mod size;

use anyhow::{Result, bail};

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("build-scenes") => scenes::build_all(),
        Some("size-check") => size::run(),
        _ => bail!("usage: cargo xtask <build-scenes | size-check>"),
    }
}
