use langchainx_diagnostics::{
    DefaultDiagnosticSourceSanitizer, DiagnosticResultExt, DiagnosticSourceKind,
    DiagnosticSourceSanitizer,
};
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

#[test]
fn source_limits_preserve_utf8_and_line_bounds() {
    let source = (0..120)
        .map(|_| format!("{}\n", "\u{1F980}".repeat(30)))
        .collect::<String>();
    let sanitized = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Other,
        "oversized.txt",
        &source,
    );
    let text = sanitized.source().inner();

    assert!(text.len() <= 8 * 1024);
    assert!(text.lines().count() <= 100);
    assert!(sanitized.is_truncated());
    assert!(text.is_char_boundary(text.len()));
}
