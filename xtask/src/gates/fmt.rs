//! fmt — cargo fmt check gate.

use anyhow::Result;
use xshell::{Shell, cmd};

use super::gate::compile_gate_failure;

/// `cargo fmt --all -- --check`
pub fn fmt_check(sh: &Shell) -> Result<()> {
    cmd!(sh, "cargo fmt --all -- --check")
        .run()
        .map_err(|error| compile_gate_failure("format check", error))
}
