//! Integration tests for diagnostic report conversion and source sanitization.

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

#[test]
fn url_sources_strip_credentials_query_and_fragment() {
    let source = "https://user:pass@example.com:8443/path/to/item?api_key=secret#fragment";
    let sanitized = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        source,
    );
    let text = sanitized.source().inner();

    assert_eq!(text, "https://example.com:8443/path/to/item");
    assert!(!text.chars().any(char::is_control));

    let controlled = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        "https://user:pass@example.com/\u{009d}token=secret\u{009c}",
    );
    assert_eq!(controlled.source().inner(), "[REDACTED_CONTROL_SEQUENCE]");
}

#[test]
fn url_sources_reject_malformed_authorities() {
    let sanitizer = DefaultDiagnosticSourceSanitizer::default();
    let scheme_relative = sanitizer.sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        "//user:pass@example.com/path",
    );
    let malformed = sanitizer.sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        "https:////user:pass@example.com/path",
    );
    let ambiguous_password = sanitizer.sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        "https://user:password",
    );
    let bracketed_password = sanitizer.sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        "https://[user:password]/",
    );
    let multiline_userinfo = sanitizer.sanitize(
        DiagnosticSourceKind::Url,
        "request-url",
        "https://sensitive-user\n:password@example.com/",
    );

    assert_eq!(scheme_relative.source().inner(), "[INVALID_URL]");
    assert_eq!(malformed.source().inner(), "https://example.com/path");
    assert_eq!(ambiguous_password.source().inner(), "[INVALID_URL]");
    assert_eq!(bracketed_password.source().inner(), "[INVALID_URL]");
    assert_eq!(multiline_userinfo.source().inner(), "https://example.com/");
}

#[test]
fn controls_are_removed_from_non_url_sources() {
    let source = "safe\u{1b}]0;api_key=osc-secret\u{7}tail\u{1b}[31mred\u{1b}[31";
    let sanitized = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Other,
        "terminal.txt",
        source,
    );

    assert_eq!(sanitized.source().inner(), "[REDACTED_CONTROL_SEQUENCE]");

    let c1 = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Other,
        "c1.txt",
        "safe\u{009d}token=c1-secret\u{009c}tail",
    );
    assert_eq!(c1.source().inner(), "[REDACTED_CONTROL_SEQUENCE]");
}

#[test]
fn embedded_credential_assignments_redact_the_whole_line() {
    let source = "prefix token=embedded-secret suffix\n{\"api_key\": \"json-secret\"}\nX-Api-Key: header-secret\nSet-Cookie: cookie-secret\nOPENAI_API_KEY=openai-secret\nclient_secret=client-secret\naccess_token=access-secret\nAWS_SECRET_ACCESS_KEY=aws-secret\nREFRESH_TOKEN_VALUE=refresh-secret\nAuthorization:\n first continuation-secret\n second continuation-secret";
    let sanitized = DefaultDiagnosticSourceSanitizer::default().sanitize(
        DiagnosticSourceKind::Configuration,
        "embedded.txt",
        source,
    );
    let text = sanitized.source().inner();

    for secret in [
        "embedded-secret",
        "json-secret",
        "header-secret",
        "cookie-secret",
        "openai-secret",
        "client-secret",
        "access-secret",
        "aws-secret",
        "refresh-secret",
        "continuation-secret",
    ] {
        assert!(!text.contains(secret));
    }
}
