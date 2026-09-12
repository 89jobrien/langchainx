//! Top-level error aggregation for langchainx subsystems.
use std::fmt;

use langchainx_diagnostics::{
    BoxDiagnostic, Diagnostic, Severity, SourceCode, miette::LabeledSpan,
};
use thiserror::Error;

type BoxError = BoxDiagnostic;

/// Top-level error type for the langchainx library.
///
/// Each variant wraps a boxed dynamic error so that `langchainx-core` does not
/// depend on the higher-level crates that define subsystem-specific error types.
/// `From` implementations for the concrete subsystem error types are provided in
/// the root `langchainx` crate (`src/errors.rs`).
#[derive(Error, Debug)]
pub enum LangChainError {
    #[error("LLM error: {0}")]
    /// An error reported by a language model backend.
    LLM(BoxError),

    #[error("Chain error: {0}")]
    /// An error reported while running a chain.
    Chain(BoxError),

    #[error("Agent error: {0}")]
    /// An error reported while running an agent.
    Agent(BoxError),

    #[error("Prompt error: {0}")]
    /// An error reported while formatting a prompt.
    Prompt(BoxError),

    #[error("Output parser error: {0}")]
    /// An error reported while parsing model output.
    OutputParser(BoxError),

    #[error("Document loader error: {0}")]
    /// An error reported while loading documents.
    Loader(BoxError),

    #[error("Text splitter error: {0}")]
    /// An error reported while splitting text.
    TextSplitter(BoxError),

    #[error("Embedder error: {0}")]
    /// An error reported while generating embeddings.
    Embedder(BoxError),

    #[error("Vector store error: {0}")]
    /// An error reported by a vector store.
    VectorStore(BoxError),
}

impl LangChainError {
    fn inner_diagnostic(&self) -> &(dyn Diagnostic + Send + Sync + 'static) {
        match self {
            Self::LLM(error)
            | Self::Chain(error)
            | Self::Agent(error)
            | Self::Prompt(error)
            | Self::OutputParser(error)
            | Self::Loader(error)
            | Self::TextSplitter(error)
            | Self::Embedder(error)
            | Self::VectorStore(error) => error.as_ref(),
        }
    }
}

impl Diagnostic for LangChainError {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.inner_diagnostic().code()
    }

    fn severity(&self) -> Option<Severity> {
        self.inner_diagnostic().severity()
    }

    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.inner_diagnostic().help()
    }

    fn url<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.inner_diagnostic().url()
    }

    fn source_code(&self) -> Option<&dyn SourceCode> {
        self.inner_diagnostic().source_code()
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        self.inner_diagnostic().labels()
    }

    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> {
        self.inner_diagnostic().related()
    }

    fn diagnostic_source(&self) -> Option<&dyn Diagnostic> {
        self.inner_diagnostic().diagnostic_source()
    }
}

#[cfg(test)]
mod tests {
    use std::fmt;

    use langchainx_diagnostics::{
        DefaultDiagnosticSourceSanitizer, Diagnostic, DiagnosticSourceKind,
        DiagnosticSourceSanitizer, NamedSource, Severity, SourceCode, SourceSpan, miette,
        miette::LabeledSpan,
    };
    use thiserror::Error;

    use super::LangChainError;

    #[derive(Debug, Diagnostic, Error)]
    #[error("leaf diagnostic")]
    #[diagnostic(code(langchainx::test::leaf))]
    struct LeafDiagnostic;

    #[derive(Debug, Error)]
    #[error("inner diagnostic")]
    struct InnerDiagnostic {
        source: NamedSource<String>,
        span: SourceSpan,
        related: Vec<LeafDiagnostic>,
        #[source]
        cause: LeafDiagnostic,
    }

    impl Diagnostic for InnerDiagnostic {
        fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
            Some(Box::new("langchainx::test::inner"))
        }

        fn severity(&self) -> Option<Severity> {
            Some(Severity::Warning)
        }

        fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
            Some(Box::new("inner help"))
        }

        fn url<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
            Some(Box::new("https://example.com/diagnostics/inner"))
        }

        fn source_code(&self) -> Option<&dyn SourceCode> {
            Some(&self.source)
        }

        fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
            Some(Box::new(std::iter::once(LabeledSpan::new_with_span(
                Some("invalid input".to_owned()),
                self.span,
            ))))
        }

        fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> {
            Some(Box::new(
                self.related.iter().map(|item| item as &dyn Diagnostic),
            ))
        }

        fn diagnostic_source(&self) -> Option<&dyn Diagnostic> {
            Some(&self.cause)
        }
    }

    #[test]
    fn langchain_error_delegates_inner_diagnostic() {
        let error = LangChainError::Agent(Box::new(InnerDiagnostic {
            source: DefaultDiagnosticSourceSanitizer::default()
                .sanitize(DiagnosticSourceKind::Other, "input.txt", "bad input")
                .into_source(),
            span: (0, 3).into(),
            related: vec![LeafDiagnostic],
            cause: LeafDiagnostic,
        }));

        assert_eq!(
            error.code().map(|code| code.to_string()).as_deref(),
            Some("langchainx::test::inner")
        );
        assert_eq!(
            error.help().map(|help| help.to_string()).as_deref(),
            Some("inner help")
        );
        assert_eq!(error.severity(), Some(Severity::Warning));
        assert_eq!(
            error.url().map(|url| url.to_string()).as_deref(),
            Some("https://example.com/diagnostics/inner")
        );
        assert!(error.source_code().is_some());
        assert_eq!(error.labels().into_iter().flatten().count(), 1);
        assert_eq!(error.related().into_iter().flatten().count(), 1);
        assert_eq!(
            error
                .diagnostic_source()
                .and_then(Diagnostic::code)
                .map(|code| code.to_string())
                .as_deref(),
            Some("langchainx::test::leaf")
        );
    }
}
