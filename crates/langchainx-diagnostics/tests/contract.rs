use langchainx_diagnostics::DiagnosticResultExt;
use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
#[error("synthetic failure")]
#[diagnostic(code(langchainx::diagnostics::synthetic_failure))]
struct SyntheticError;

#[test]
fn typed_result_converts_to_miette_report() {
    let report = Err::<(), _>(SyntheticError)
        .into_diagnostic_result()
        .expect_err("synthetic result should fail");

    assert_eq!(
        report.code().map(|code| code.to_string()).as_deref(),
        Some("langchainx::diagnostics::synthetic_failure")
    );
}
