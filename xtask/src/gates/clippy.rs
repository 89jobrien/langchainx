//! clippy — cargo clippy gate.

use anyhow::Result;
use xshell::{Shell, cmd};

use super::gate::compile_gate_failure;

/// `cargo clippy --all-features -- -D warnings`
pub fn clippy(sh: &Shell) -> Result<()> {
    cmd!(sh, "cargo clippy --all-features -- -D warnings")
        .run()
        .map_err(|error| compile_gate_failure("Clippy", error))
}
