//! Errors produced while configuring or running text splitters.
use langchainx_diagnostics::{Diagnostic, miette};
use text_splitter::ChunkConfigError;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced by text splitters.
pub enum TextSplitterError {
    #[error("Empty input text")]
    #[diagnostic(
        code(langchainx::text_splitter::empty_input_text),
        help("provide non-empty input text")
    )]
    /// Input text was empty where content was required.
    EmptyInputText,

    #[error("Mismatch metadata and text")]
    #[diagnostic(
        code(langchainx::text_splitter::metadata_text_mismatch),
        help("provide one metadata map for each input text")
    )]
    /// The number of metadata maps did not match the number of input texts.
    MetadataTextMismatch,

    #[error("Tokenizer not found")]
    #[diagnostic(
        code(langchainx::text_splitter::tokenizer_not_found),
        help("configure a supported tokenizer name")
    )]
    /// The configured tokenizer name is unsupported.
    TokenizerNotFound,

    #[error("Tokenizer creation failed due to invalid tokenizer")]
    #[diagnostic(
        code(langchainx::text_splitter::invalid_tokenizer),
        help("verify the tokenizer configuration and vocabulary")
    )]
    /// The configured tokenizer could not be initialized.
    InvalidTokenizer,

    #[error("Tokenizer creation failed due to invalid model")]
    #[diagnostic(
        code(langchainx::text_splitter::invalid_model),
        help("configure a model with a supported tokenizer")
    )]
    /// The configured model could not be resolved to a tokenizer.
    InvalidModel,

    #[error("Invalid chunk overlap and size")]
    #[diagnostic(
        code(langchainx::text_splitter::invalid_splitter_options),
        help("set a nonzero chunk size and keep overlap below it")
    )]
    /// Chunk size and overlap do not form a valid configuration.
    InvalidSplitterOptions,

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::text_splitter::other_error),
        help("inspect the splitter input and configuration")
    )]
    /// A splitter-specific error not represented by another variant.
    OtherError(String),
}

impl From<ChunkConfigError> for TextSplitterError {
    fn from(_: ChunkConfigError) -> Self {
        Self::InvalidSplitterOptions
    }
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::TextSplitterError;

    #[test]
    fn splitter_errors_expose_diagnostic_metadata() {
        let cases = [
            (
                TextSplitterError::EmptyInputText,
                "langchainx::text_splitter::empty_input_text",
                "provide non-empty input text",
            ),
            (
                TextSplitterError::MetadataTextMismatch,
                "langchainx::text_splitter::metadata_text_mismatch",
                "provide one metadata map for each input text",
            ),
            (
                TextSplitterError::TokenizerNotFound,
                "langchainx::text_splitter::tokenizer_not_found",
                "configure a supported tokenizer name",
            ),
            (
                TextSplitterError::InvalidTokenizer,
                "langchainx::text_splitter::invalid_tokenizer",
                "verify the tokenizer configuration and vocabulary",
            ),
            (
                TextSplitterError::InvalidModel,
                "langchainx::text_splitter::invalid_model",
                "configure a model with a supported tokenizer",
            ),
            (
                TextSplitterError::InvalidSplitterOptions,
                "langchainx::text_splitter::invalid_splitter_options",
                "set a nonzero chunk size and keep overlap below it",
            ),
            (
                TextSplitterError::OtherError("split failed".to_owned()),
                "langchainx::text_splitter::other_error",
                "inspect the splitter input and configuration",
            ),
        ];

        let mut codes = std::collections::HashSet::new();
        for (error, expected_code, expected_help) in cases {
            let code = error.code().expect("diagnostic code").to_string();
            assert_eq!(code, expected_code);
            assert!(codes.insert(code), "diagnostic codes must be unique");
            assert_eq!(
                error.help().map(|help| help.to_string()).as_deref(),
                Some(expected_help)
            );
        }
    }
}
