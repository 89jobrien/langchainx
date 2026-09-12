//! Errors produced while formatting prompt templates and messages.
use langchainx_diagnostics::{Diagnostic, miette};
use serde_json::Error as SerdeJsonError;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while constructing a prompt.
pub enum PromptError {
    #[error("Variable {0} is missing from input variables")]
    #[diagnostic(
        code(langchainx::prompt::missing_variable),
        help("provide the missing prompt variable `{0}`")
    )]
    /// A required template variable was not supplied.
    MissingVariable(String),

    #[error("Serialization error: {0}")]
    #[diagnostic(
        code(langchainx::prompt::serialization_error),
        help("verify message placeholder data is valid JSON")
    )]
    /// Message placeholder data could not be deserialized.
    SerializationError(#[from] SerdeJsonError),

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::prompt::other_error),
        help("inspect the prompt template and input variables")
    )]
    /// A prompt error not covered by a structured variant.
    OtherError(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::PromptError;

    #[test]
    fn prompt_errors_expose_diagnostic_metadata() {
        let serialization_error =
            serde_json::from_str::<serde_json::Value>("{").expect_err("incomplete JSON must fail");
        let cases = [
            (
                PromptError::MissingVariable("question".to_owned()),
                "langchainx::prompt::missing_variable",
                "provide the missing prompt variable `question`",
            ),
            (
                PromptError::SerializationError(serialization_error),
                "langchainx::prompt::serialization_error",
                "verify message placeholder data is valid JSON",
            ),
            (
                PromptError::OtherError("invalid template".to_owned()),
                "langchainx::prompt::other_error",
                "inspect the prompt template and input variables",
            ),
        ];

        for (error, expected_code, expected_help) in cases {
            assert_eq!(
                error.code().map(|code| code.to_string()).as_deref(),
                Some(expected_code)
            );
            assert_eq!(
                error.help().map(|help| help.to_string()).as_deref(),
                Some(expected_help)
            );
        }
    }
}
