//! Errors produced while building and executing chains.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

use crate::{language_models::LLMError, output_parsers::OutputParserError, prompt::PromptError};

#[derive(Debug, Diagnostic, Error)]
/// An error produced by chain configuration, input validation, or execution.
pub enum ChainError {
    #[error("LLM error: {0}")]
    #[diagnostic(transparent)]
    /// The configured language model failed.
    LLMError(#[from] LLMError),

    #[error("Retriever error: {0}")]
    #[diagnostic(
        code(langchainx::chain::retriever_error),
        help("verify the retriever configuration and vector store availability")
    )]
    /// A retriever failed to load relevant documents.
    RetrieverError(String),

    #[error("OutputParser error: {0}")]
    #[diagnostic(transparent)]
    /// The configured output parser rejected a generation.
    OutputParser(#[from] OutputParserError),

    #[error("Prompt error: {0}")]
    #[diagnostic(transparent)]
    /// Prompt formatting or rendering failed.
    PromptError(#[from] PromptError),

    #[error("Missing Object On Builder: {0}")]
    #[diagnostic(
        code(langchainx::chain::missing_object),
        help("configure every required chain builder component")
    )]
    /// A required builder component was not configured.
    MissingObject(String),

    #[error("Missing input variable `{key}`: expected {expected:?}, got {provided:?}")]
    #[diagnostic(
        code(langchainx::chain::missing_input_variable),
        help("provide every input key required by the chain")
    )]
    /// One of the chain's required input variables was absent.
    MissingInputVariable {
        /// The first required key that was missing.
        key: String,
        /// All keys required by the chain.
        expected: Vec<String>,
        /// Keys present in the supplied input.
        provided: Vec<String>,
    },

    #[error("Serde json error: {0}")]
    #[diagnostic(
        code(langchainx::chain::serde_json_error),
        help("verify the chain input and output contain valid JSON values")
    )]
    /// Chain data could not be serialized or deserialized as JSON.
    SerdeJsonError(#[from] serde_json::Error),

    #[error("Incorrect input variable: expected type {expected_type}, {source}")]
    #[diagnostic(
        code(langchainx::chain::incorrect_input_variable),
        help("provide the input value using the type required by the chain")
    )]
    /// An input value could not be decoded as the type expected by the chain.
    IncorrectInputVariable {
        /// The JSON decoding failure.
        source: serde_json::Error,
        /// A human-readable name for the required input type.
        expected_type: String,
    },

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::chain::other_error),
        help("inspect the chain configuration and execution context")
    )]
    /// A chain-specific failure not represented by another variant.
    OtherError(String),

    #[error("Database error: {0}")]
    #[diagnostic(
        code(langchainx::chain::database_error),
        help("verify the database connection and generated query")
    )]
    /// A database operation failed.
    DatabaseError(String),

    #[error("Agent error: {0}")]
    #[diagnostic(
        code(langchainx::chain::agent_error),
        help("inspect the agent plan, selected tool, and tool input")
    )]
    /// An agent used as a chain failed while planning or running a tool.
    AgentError(String),

    #[error("unsupported chain operation: {operation}")]
    #[diagnostic(
        code(langchainx::chain::unsupported_operation),
        help("use a chain implementation that supports the requested operation")
    )]
    /// The selected chain implementation does not support an optional operation.
    UnsupportedOperation {
        /// Name of the unsupported operation.
        operation: &'static str,
    },
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::ChainError;
    use crate::{
        language_models::LLMError, output_parsers::OutputParserError, prompt::PromptError,
    };

    #[test]
    fn chain_errors_expose_diagnostic_metadata() {
        let serde_error =
            serde_json::from_str::<serde_json::Value>("{").expect_err("incomplete JSON must fail");
        let input_error = serde_json::from_str::<Vec<String>>("{}")
            .expect_err("object cannot decode as string list");
        let cases = [
            (
                ChainError::LLMError(LLMError::OtherError("provider failed".to_owned())),
                "langchainx::llm::other_error",
            ),
            (
                ChainError::RetrieverError("lookup failed".to_owned()),
                "langchainx::chain::retriever_error",
            ),
            (
                ChainError::OutputParser(OutputParserError::ParsingError(
                    "invalid output".to_owned(),
                )),
                "langchainx::output_parser::parsing",
            ),
            (
                ChainError::PromptError(PromptError::MissingVariable("input".to_owned())),
                "langchainx::prompt::missing_variable",
            ),
            (
                ChainError::MissingObject("llm".to_owned()),
                "langchainx::chain::missing_object",
            ),
            (
                ChainError::MissingInputVariable {
                    key: "input".to_owned(),
                    expected: vec!["input".to_owned()],
                    provided: Vec::new(),
                },
                "langchainx::chain::missing_input_variable",
            ),
            (
                ChainError::SerdeJsonError(serde_error),
                "langchainx::chain::serde_json_error",
            ),
            (
                ChainError::IncorrectInputVariable {
                    source: input_error,
                    expected_type: "string list".to_owned(),
                },
                "langchainx::chain::incorrect_input_variable",
            ),
            (
                ChainError::OtherError("execution failed".to_owned()),
                "langchainx::chain::other_error",
            ),
            (
                ChainError::DatabaseError("query failed".to_owned()),
                "langchainx::chain::database_error",
            ),
            (
                ChainError::AgentError("planning failed".to_owned()),
                "langchainx::chain::agent_error",
            ),
            (
                ChainError::UnsupportedOperation {
                    operation: "stream",
                },
                "langchainx::chain::unsupported_operation",
            ),
        ];

        let mut codes = std::collections::HashSet::new();
        for (error, expected_code) in cases {
            let code = error.code().expect("diagnostic code").to_string();
            assert_eq!(code, expected_code);
            assert!(codes.insert(code), "diagnostic codes must be unique");
            assert!(error.help().is_some());
        }
    }
}
