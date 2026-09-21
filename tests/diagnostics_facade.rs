//! Verifies that the facade re-exports shared diagnostic traits and `miette`.

use langchainx::diagnostics::{DiagnosticResultExt, LangChainDiagnostic, miette};

fn assert_diagnostic<T: LangChainDiagnostic>() {}

fn assert_extension<T: DiagnosticResultExt<()>>() {}

#[test]
fn facade_exports_diagnostic_contract() {
    let _ = assert_diagnostic::<FacadeError>;
    let _ = assert_extension::<Result<(), FacadeError>>;
}

#[derive(Debug, miette::Diagnostic, thiserror::Error)]
#[error("facade error")]
struct FacadeError;
