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

#[test]
fn source_sanitizer_redacts_credentials() {
    let source = "api_key=alpha\nAPIKEY: beta\ntoken gamma\nsecret=delta\npassword: epsilon\nAuthorization Bearer zeta\ncookie=session\nappid theta";
    let sanitized = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Configuration,
        "credentials.env",
        source,
    );
    let text = sanitized.source().inner();

    for secret in [
        "alpha", "beta", "gamma", "delta", "epsilon", "Bearer", "zeta", "session", "theta",
    ] {
        assert!(!text.contains(secret), "secret remained visible: {secret}");
    }
    for replacement in [
        "[REDACTED_API_KEY]",
        "[REDACTED_APIKEY]",
        "[REDACTED_TOKEN]",
        "[REDACTED_SECRET]",
        "[REDACTED_PASSWORD]",
        "[REDACTED_AUTHORIZATION]",
        "[REDACTED_COOKIE]",
        "[REDACTED_APPID]",
    ] {
        assert!(text.contains(replacement));
    }
}
