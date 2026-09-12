//! Errors reported by the Anthropic API.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Anthropic API error categories.
pub enum AnthropicError {
    #[error("Anthropic API error: Invalid request - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::invalid_request_error),
        help("inspect the request body, model, and generation parameters")
    )]
    /// The request body or parameters were invalid.
    InvalidRequestError(String),

    #[error("Anthropic API error: Authentication failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::authentication_error),
        help("verify the CLAUDE_API_KEY credential")
    )]
    /// Authentication credentials were missing or invalid.
    AuthenticationError(String),

    #[error("Anthropic API error: Permission denied - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::permission_error),
        help("verify the credential can access the requested model")
    )]
    /// The credentials lack permission for the requested operation.
    PermissionError(String),

    #[error("Anthropic API error: Not found - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::not_found_error),
        help("verify the model or resource identifier")
    )]
    /// The requested Anthropic resource was not found.
    NotFoundError(String),

    #[error("Anthropic API error: Rate limit exceeded - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::rate_limit_error),
        help("retry with backoff or reduce the request rate")
    )]
    /// The request exceeded an Anthropic rate limit.
    RateLimitError(String),

    #[error("Anthropic API error: Internal error - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::api_error),
        help("retry later and inspect Anthropic service status")
    )]
    /// Anthropic reported an internal API failure.
    ApiError(String),

    #[error("Anthropic API error: Overloaded - {0}")]
    #[diagnostic(
        code(langchainx::llm::anthropic::overloaded_error),
        help("retry with backoff after the service load decreases")
    )]
    /// Anthropic's service was temporarily overloaded.
    OverloadedError(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::AnthropicError;

    #[test]
    fn anthropic_errors_expose_stable_codes() {
        let cases = [
            (
                AnthropicError::InvalidRequestError("bad parameter".to_owned()),
                "langchainx::llm::anthropic::invalid_request_error",
                "inspect the request body, model, and generation parameters",
            ),
            (
                AnthropicError::AuthenticationError("invalid key".to_owned()),
                "langchainx::llm::anthropic::authentication_error",
                "verify the CLAUDE_API_KEY credential",
            ),
            (
                AnthropicError::PermissionError("forbidden".to_owned()),
                "langchainx::llm::anthropic::permission_error",
                "verify the credential can access the requested model",
            ),
            (
                AnthropicError::NotFoundError("missing model".to_owned()),
                "langchainx::llm::anthropic::not_found_error",
                "verify the model or resource identifier",
            ),
            (
                AnthropicError::RateLimitError("too many requests".to_owned()),
                "langchainx::llm::anthropic::rate_limit_error",
                "retry with backoff or reduce the request rate",
            ),
            (
                AnthropicError::ApiError("service failure".to_owned()),
                "langchainx::llm::anthropic::api_error",
                "retry later and inspect Anthropic service status",
            ),
            (
                AnthropicError::OverloadedError("busy".to_owned()),
                "langchainx::llm::anthropic::overloaded_error",
                "retry with backoff after the service load decreases",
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
