//! Errors reported by the DeepSeek API.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// DeepSeek API error categories.
pub enum DeepseekError {
    #[error("Deepseek API error: Invalid Format - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::invalid_format_error),
        help("inspect the request payload and content type")
    )]
    /// The request format was invalid.
    InvalidFormatError(String),

    #[error("Deepseek API error: Authentication Failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::authentication_error),
        help("verify the DEEPSEEK_API_KEY credential")
    )]
    /// Authentication credentials were invalid.
    AuthenticationError(String),

    #[error("Deepseek API error: Insufficient Balance - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::insufficient_balance_error),
        help("add account credit or verify the billing configuration")
    )]
    /// The account lacks sufficient balance for the request.
    InsufficientBalanceError(String),

    #[error("Deepseek API error: Invalid Parameters - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::invalid_parameters_error),
        help("inspect the model, messages, and generation parameters")
    )]
    /// One or more request parameters were invalid.
    InvalidParametersError(String),

    #[error("Deepseek API error: Rate Limit Reached - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::rate_limit_error),
        help("retry with backoff or reduce the request rate")
    )]
    /// The request exceeded a DeepSeek rate limit.
    RateLimitError(String),

    #[error("Deepseek API error: Server Error - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::server_error),
        help("retry later and inspect DeepSeek service status")
    )]
    /// DeepSeek reported an internal server error.
    ServerError(String),

    #[error("Deepseek API error: Server Overloaded - {0}")]
    #[diagnostic(
        code(langchainx::llm::deepseek::server_overloaded_error),
        help("retry with backoff after the service load decreases")
    )]
    /// DeepSeek's service was temporarily overloaded.
    ServerOverloadedError(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::DeepseekError;

    #[test]
    fn deepseek_errors_expose_stable_codes() {
        let cases = [
            (
                DeepseekError::InvalidFormatError("bad body".to_owned()),
                "langchainx::llm::deepseek::invalid_format_error",
                "inspect the request payload and content type",
            ),
            (
                DeepseekError::AuthenticationError("invalid key".to_owned()),
                "langchainx::llm::deepseek::authentication_error",
                "verify the DEEPSEEK_API_KEY credential",
            ),
            (
                DeepseekError::InsufficientBalanceError("no credit".to_owned()),
                "langchainx::llm::deepseek::insufficient_balance_error",
                "add account credit or verify the billing configuration",
            ),
            (
                DeepseekError::InvalidParametersError("bad model".to_owned()),
                "langchainx::llm::deepseek::invalid_parameters_error",
                "inspect the model, messages, and generation parameters",
            ),
            (
                DeepseekError::RateLimitError("too many requests".to_owned()),
                "langchainx::llm::deepseek::rate_limit_error",
                "retry with backoff or reduce the request rate",
            ),
            (
                DeepseekError::ServerError("internal".to_owned()),
                "langchainx::llm::deepseek::server_error",
                "retry later and inspect DeepSeek service status",
            ),
            (
                DeepseekError::ServerOverloadedError("busy".to_owned()),
                "langchainx::llm::deepseek::server_overloaded_error",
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
