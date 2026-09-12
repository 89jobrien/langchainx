//! build — cargo build gate.

use anyhow::Result;
use xshell::{Shell, cmd};

use super::gate::compile_gate_failure;

/// `cargo build --release --all-features`
pub fn build(sh: &Shell) -> Result<()> {
    cmd!(sh, "cargo build --release --all-features")
        .run()
        .map_err(|error| compile_gate_failure("release build", error))
}
