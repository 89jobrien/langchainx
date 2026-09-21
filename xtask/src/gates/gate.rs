//! gate — composable gate runner.
//!
//! `Gate` represents a single named check. `GateRunner` sequences gates and
//! reports results, stopping on first failure unless configured otherwise.

use crate::trace;
use anyhow::Result;
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;
use xshell::Shell;

#[derive(Debug, Diagnostic, Error)]
#[error("{operation} gate failed: {source:#}")]
#[diagnostic(
    code(xtask::gate::failed),
    help("inspect the gate output, correct the reported failure, and rerun the gate")
)]
struct GateFailure {
    operation: &'static str,
    #[source]
    source: anyhow::Error,
}

#[derive(Debug, Diagnostic, Error)]
#[error("{operation} failed: {details}")]
#[diagnostic(
    code(xtask::gate::compile_failed),
    help("correct the compiler-reported problem and rerun this gate")
)]
struct CompileGateFailure {
    operation: &'static str,
    details: String,
}

pub(super) fn compile_gate_failure(
    operation: &'static str,
    error: impl std::fmt::Display,
) -> anyhow::Error {
    CompileGateFailure {
        operation,
        details: error.to_string(),
    }
    .into()
}

#[derive(Debug, Diagnostic, Error)]
#[error("{operation} failed: {details}")]
#[diagnostic(
    code(xtask::gate::validation_failed),
    help("correct the validation finding and rerun this gate")
)]
struct ValidationGateFailure {
    operation: &'static str,
    details: String,
}

pub(super) fn validation_gate_failure(
    operation: &'static str,
    error: impl std::fmt::Display,
) -> anyhow::Error {
    ValidationGateFailure {
        operation,
        details: error.to_string(),
    }
    .into()
}

/// A single quality gate: a name and a function to run.
pub struct Gate {
    pub name: &'static str,
    run: fn(&Shell) -> Result<()>,
}

impl Gate {
    /// Creates a named quality gate backed by `run`.
    pub fn new(name: &'static str, run: fn(&Shell) -> Result<()>) -> Self {
        Self { name, run }
    }

    /// Executes the gate, records trace events, and adds gate context to failures.
    pub fn run(&self, sh: &Shell) -> Result<()> {
        eprintln!("[ gate ] {}", self.name);
        let id = trace::trace_gate_start(self.name);
        match (self.run)(sh) {
            Ok(()) => {
                trace::trace_gate_end(id);
                Ok(())
            }
            Err(e) => {
                trace::trace_gate_error(id, &format!("{e:#}"));
                Err(GateFailure {
                    operation: self.name,
                    source: e,
                }
                .into())
            }
        }
    }
}

/// Runs a sequence of gates in order, stopping on first failure.
pub fn run_gates(sh: &Shell, gates: &[Gate]) -> Result<()> {
    for gate in gates {
        gate.run(sh)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failing_gate(_shell: &Shell) -> Result<()> {
        anyhow::bail!("compiler exited with status 1")
    }

    #[test]
    fn gate_wrapper_preserves_miette_context() {
        let shell = Shell::new().expect("test shell");
        let error = Gate::new("compile", failing_gate)
            .run(&shell)
            .expect_err("gate must fail");
        let failure = error
            .downcast_ref::<GateFailure>()
            .expect("typed gate diagnostic");

        assert_eq!(failure.operation, "compile");
        assert!(
            failure
                .to_string()
                .contains("compiler exited with status 1")
        );
        assert!(langchainx_diagnostics::Diagnostic::code(failure).is_some());
    }

    #[test]
    fn compile_gate_failures_render_operation_context() {
        for operation in ["format", "Clippy", "release build"] {
            let error = compile_gate_failure(operation, "compiler exited with status 1");
            let message = error.to_string();

            assert!(message.contains(operation));
            assert!(message.contains("compiler exited with status 1"));
        }
    }

    #[test]
    fn validation_gate_failures_render_operation_context() {
        for operation in ["dependency audit", "release tests"] {
            let error = validation_gate_failure(operation, "validation exited with status 1");
            let message = error.to_string();

            assert!(message.contains(operation));
            assert!(message.contains("validation exited with status 1"));
        }
    }
}
