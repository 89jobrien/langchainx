//! Errors returned by language-model clients.
use async_openai::error::OpenAIError;
use langchainx_diagnostics::{Diagnostic, miette};
#[cfg(feature = "ollama")]
use ollama_rs::error::OllamaError;
use reqwest::Error as ReqwestError;
use serde_json::Error as SerdeJsonError;
use thiserror::Error;
use tokio::time::error::Elapsed;

use crate::{AnthropicError, DeepseekError, QwenError};

#[derive(Debug, Diagnostic, Error)]
/// Errors that can occur while preparing, sending, or parsing model requests.
pub enum LLMError {
    #[error("OpenAI error: {0}")]
    #[diagnostic(
        code(langchainx::llm::open_ai_error),
        help("inspect the OpenAI request and client configuration")
    )]
    /// The OpenAI-compatible client returned an error.
    OpenAIError(#[from] OpenAIError),

    #[error("Anthropic error: {0}")]
    #[diagnostic(transparent)]
    /// The Anthropic API returned an error.
    AnthropicError(#[from] AnthropicError),

    #[error("Qwen error: {0}")]
    #[diagnostic(transparent)]
    /// The Qwen API returned an error.
    QwenError(#[from] QwenError),

    #[error("Deepseek error: {0}")]
    #[diagnostic(transparent)]
    /// The DeepSeek API returned an error.
    DeepseekError(#[from] DeepseekError),

    #[cfg(feature = "ollama")]
    #[error("Ollama error: {0}")]
    #[diagnostic(
        code(langchainx::llm::ollama_error),
        help("verify the Ollama endpoint and requested local model")
    )]
    /// The Ollama client returned an error.
    OllamaError(#[from] OllamaError),

    #[error("Network request failed: {0}")]
    #[diagnostic(
        code(langchainx::llm::request_error),
        help("verify the provider endpoint and network connectivity")
    )]
    /// An HTTP request failed.
    RequestError(#[from] ReqwestError),

    #[error("JSON serialization/deserialization error: {0}")]
    #[diagnostic(
        code(langchainx::llm::serde_error),
        help("inspect the provider payload schema and field types")
    )]
    /// JSON serialization or deserialization failed.
    SerdeError(#[from] SerdeJsonError),

    #[error("IO error: {0}")]
    #[diagnostic(
        code(langchainx::llm::io_error),
        help("verify the local file, socket, and process permissions")
    )]
    /// A local I/O operation failed.
    IoError(#[from] std::io::Error),

    #[error("Operation timed out")]
    #[diagnostic(
        code(langchainx::llm::timeout),
        help("retry the operation or increase the configured timeout")
    )]
    /// An operation exceeded its allotted time.
    Timeout(#[from] Elapsed),

    #[error("Invalid URL: {0}")]
    #[diagnostic(
        code(langchainx::llm::invalid_url),
        help("configure a valid absolute provider URL")
    )]
    /// A configured or returned URL was invalid.
    InvalidUrl(String),

    #[error("Content not found in response: Expected at {0}")]
    #[diagnostic(
        code(langchainx::llm::content_not_found),
        help("verify the provider response format and selected model")
    )]
    /// An expected field was absent from a provider response.
    ContentNotFound(String),

    #[error("Parsing error: {0}")]
    #[diagnostic(
        code(langchainx::llm::parsing_error),
        help("inspect the provider response format")
    )]
    /// Provider data could not be parsed.
    ParsingError(String),

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::llm::other_error),
        help("inspect the model request and provider response context")
    )]
    /// An error not represented by a more specific variant.
    OtherError(String),
}

#[cfg(test)]
mod tests {
    use std::{future::pending, time::Duration};

    use langchainx_diagnostics::Diagnostic;

    use super::LLMError;
    use crate::AnthropicError;

    #[tokio::test]
    async fn llm_error_forwards_provider_diagnostics() {
        let provider = LLMError::AnthropicError(AnthropicError::RateLimitError("busy".into()));
        assert_eq!(
            provider.code().map(|code| code.to_string()).as_deref(),
            Some("langchainx::llm::anthropic::rate_limit_error")
        );

        let request_error = reqwest::Client::new()
            .get("://invalid")
            .build()
            .expect_err("invalid URL must fail");
        let serde_error =
            serde_json::from_str::<serde_json::Value>("{").expect_err("incomplete JSON must fail");
        let timeout_error = tokio::time::timeout(Duration::ZERO, pending::<()>())
            .await
            .expect_err("pending future must time out");
        let cases = [
            (
                LLMError::RequestError(request_error),
                "langchainx::llm::request_error",
            ),
            (
                LLMError::SerdeError(serde_error),
                "langchainx::llm::serde_error",
            ),
            (
                LLMError::IoError(std::io::Error::other("disk")),
                "langchainx::llm::io_error",
            ),
            (LLMError::Timeout(timeout_error), "langchainx::llm::timeout"),
            (
                LLMError::InvalidUrl("bad URL".into()),
                "langchainx::llm::invalid_url",
            ),
            (
                LLMError::ContentNotFound("message.content".into()),
                "langchainx::llm::content_not_found",
            ),
            (
                LLMError::ParsingError("bad payload".into()),
                "langchainx::llm::parsing_error",
            ),
            (
                LLMError::OtherError("unknown".into()),
                "langchainx::llm::other_error",
            ),
        ];

        let mut codes = std::collections::HashSet::new();
        for (error, expected_code) in cases {
            let code = error.code().expect("diagnostic code").to_string();
            assert_eq!(code, expected_code);
            assert!(codes.insert(code));
            assert!(error.help().is_some());
        }
    }
}
