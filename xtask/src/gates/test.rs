//! test — cargo test gate.

use anyhow::Result;
use xshell::{Shell, cmd};

use super::gate::validation_gate_failure;

/// `cargo test --release --all-features`
pub fn test(sh: &Shell) -> Result<()> {
    cmd!(sh, "cargo test --release --all-features")
        .run()
        .map_err(|error| validation_gate_failure("release tests", error))
}
