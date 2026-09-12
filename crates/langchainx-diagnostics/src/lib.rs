//! Shared diagnostic contracts for langchainx.
//!
//! This crate defines the structured-error and source-sanitization boundary shared by the
//! workspace. Library errors implement [`Diagnostic`] while applications convert them to
//! [`Report`] values only at rendering boundaries.
//!
//! Diagnostic source text must pass through [`DefaultDiagnosticSourceSanitizer`] before it is
//! attached to a report. The sanitizer bounds source size, removes control bytes, and redacts
//! credential-like values.
//!
//! ```
//! use langchainx_diagnostics::{
//!     DefaultDiagnosticSourceSanitizer, DiagnosticSourceKind, DiagnosticSourceSanitizer,
//! };
//!
//! let source = DefaultDiagnosticSourceSanitizer::default().sanitize(
//!     DiagnosticSourceKind::ModelOutput,
//!     "provider-response",
//!     "api_key=secret",
//! );
//! assert!(!source.source().inner().contains("secret"));
//! ```

mod source;

pub use miette;
pub use miette::{Diagnostic, NamedSource, Report, Severity, SourceCode, SourceSpan};
pub use source::{
    DefaultDiagnosticSourceSanitizer, DiagnosticSourceKind, DiagnosticSourceLimits,
    DiagnosticSourceSanitizer, SanitizedDiagnosticSource,
};

/// An error that carries structured diagnostic metadata.
pub trait LangChainDiagnostic: std::error::Error + Diagnostic + Send + Sync + 'static {}

impl<T> LangChainDiagnostic for T where T: std::error::Error + Diagnostic + Send + Sync + 'static {}

/// A type-erased diagnostic that remains safe to transfer between threads.
pub type BoxDiagnostic = Box<dyn Diagnostic + Send + Sync + 'static>;

/// Converts a typed diagnostic result into a Miette report result.
pub trait DiagnosticResultExt<T> {
    /// Wraps the error in a report while preserving its diagnostic metadata.
    fn into_diagnostic_result(self) -> miette::Result<T>;
}

impl<T, E> DiagnosticResultExt<T> for Result<T, E>
where
    E: LangChainDiagnostic,
{
    fn into_diagnostic_result(self) -> miette::Result<T> {
        self.map_err(Report::new)
    }
}
