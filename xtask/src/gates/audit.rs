//! audit — cargo-deny advisory gate.

use anyhow::Result;
use xshell::{Shell, cmd};

use super::gate::validation_gate_failure;

/// `cargo deny check advisories`
pub fn audit(sh: &Shell) -> Result<()> {
    cmd!(sh, "cargo deny check advisories")
        .run()
        .map_err(|error| validation_gate_failure("dependency audit", error))
}
