//! Conformance assertions for diagnostic codes, help, severity, and source text.

use langchainx_diagnostics::{Diagnostic, Severity};

/// Asserts that a diagnostic exposes a code within the expected namespace.
pub fn assert_diagnostic_code_prefix<D>(diagnostic: &D, expected_prefix: &str)
where
    D: Diagnostic + ?Sized,
{
    let code = diagnostic.code().expect("diagnostic code").to_string();
    assert!(
        code.starts_with(expected_prefix),
        "diagnostic code {code:?} must start with {expected_prefix:?}"
    );
}

/// Asserts that a diagnostic provides non-empty corrective help.
pub fn assert_diagnostic_has_help<D>(diagnostic: &D)
where
    D: Diagnostic + ?Sized,
{
    let help = diagnostic.help().expect("diagnostic help").to_string();
    assert!(!help.trim().is_empty(), "diagnostic help must not be empty");
}

/// Asserts that a diagnostic reports the expected severity.
pub fn assert_diagnostic_severity<D>(diagnostic: &D, expected: Severity)
where
    D: Diagnostic + ?Sized,
{
    assert_eq!(diagnostic.severity(), Some(expected));
}

/// Asserts that a diagnostic exposes source text through Miette's source boundary.
pub fn assert_diagnostic_has_source<D>(diagnostic: &D)
where
    D: Diagnostic + ?Sized,
{
    assert!(
        diagnostic.source_code().is_some(),
        "diagnostic source required"
    );
}

#[cfg(test)]
mod tests {
    use std::fmt;

    use langchainx_diagnostics::{
        DefaultDiagnosticSourceSanitizer, Diagnostic, DiagnosticSourceKind,
        DiagnosticSourceSanitizer, NamedSource, Severity, SourceCode,
    };

    use super::{
        assert_diagnostic_code_prefix, assert_diagnostic_has_help, assert_diagnostic_has_source,
        assert_diagnostic_severity,
    };

    #[derive(Debug)]
    struct ValidDiagnostic {
        source: NamedSource<String>,
    }

    impl fmt::Display for ValidDiagnostic {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("valid diagnostic")
        }
    }

    impl std::error::Error for ValidDiagnostic {}

    impl Diagnostic for ValidDiagnostic {
        fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
            Some(Box::new("langchainx::testsuite::valid"))
        }

        fn severity(&self) -> Option<Severity> {
            Some(Severity::Warning)
        }

        fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
            Some(Box::new("correct the test input"))
        }

        fn source_code(&self) -> Option<&dyn SourceCode> {
            Some(&self.source)
        }
    }

    #[test]
    fn diagnostic_contract_helpers_accept_valid_metadata() {
        let diagnostic = ValidDiagnostic {
            source: DefaultDiagnosticSourceSanitizer::default()
                .sanitize(DiagnosticSourceKind::Other, "fixture", "safe fixture")
                .into_source(),
        };

        assert_diagnostic_code_prefix(&diagnostic, "langchainx::");
        assert_diagnostic_has_help(&diagnostic);
        assert_diagnostic_severity(&diagnostic, Severity::Warning);
        assert_diagnostic_has_source(&diagnostic);
    }
}
