//! Errors reported by the Qwen API.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Qwen API error categories.
pub enum QwenError {
    #[error("Qwen API error: Invalid parameter - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::invalid_parameter_error),
        help("inspect the model, messages, and generation parameters")
    )]
    /// A request parameter was invalid.
    InvalidParameterError(String),

    #[error("Qwen API error: Invalid API Key - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::invalid_api_key_error),
        help("verify the DASHSCOPE_API_KEY credential")
    )]
    /// The API key was missing or invalid.
    InvalidApiKeyError(String),

    #[error("Qwen API error: Network error - {0}")]
    /// A network operation failed.
    NetworkError(String),

    #[error("Qwen API error: Model Unavailable - {0}")]
    /// The requested model was temporarily unavailable.
    ModelUnavailableError(String),

    #[error("Qwen API error: Rate limit exceeded - {0}")]
    /// The model-serving service rejected or failed the request.
    ModelServingError(String),

    #[error("Qwen API error: Internal error - {0}")]
    /// Qwen reported an internal error.
    InternalError(String),

    #[error("Qwen API error: System error - {0}")]
    /// Qwen reported a system-level error.
    SystemError(String),

    #[error("Qwen API error: Billing issue - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::billing_error),
        help("review the DashScope account billing status")
    )]
    /// Billing prevented the request from being processed.
    BillingError(String),

    #[error("Qwen API error: Mismatched model - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::mismatched_model_error),
        help("select a model compatible with the requested operation")
    )]
    /// The request and selected model were incompatible.
    MismatchedModelError(String),

    #[error("Qwen API error: Duplicate custom ID - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::duplicate_custom_id_error),
        help("use a unique custom request identifier")
    )]
    /// A custom request identifier was duplicated.
    DuplicateCustomIdError(String),

    #[error("Qwen API error: Model not found - {0}")]
    /// The requested model could not be found.
    ModelNotFoundError(String),

    #[error("Qwen API error: Connection error - {0}")]
    /// The client could not connect to the API.
    APIConnectionError(String),

    #[error("Qwen API error: Prepaid bill overdue - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::prepaid_bill_overdue_error),
        help("settle the prepaid balance or add account credit")
    )]
    /// A prepaid account has an overdue balance.
    PrepaidBillOverdueError(String),

    #[error("Qwen API error: Postpaid bill overdue - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::postpaid_bill_overdue_error),
        help("settle the outstanding postpaid invoice")
    )]
    /// A postpaid account has an overdue balance.
    PostpaidBillOverdueError(String),

    #[error("Qwen API error: Commodity not purchased - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::commodity_not_purchased_error),
        help("purchase or enable the requested model service")
    )]
    /// The required model or service has not been purchased.
    CommodityNotPurchasedError(String),

    #[error("Qwen API error: Internal algorithm error - {0}")]
    /// Qwen's internal inference algorithm failed.
    InternalAlgorithmError(String),

    #[error("Qwen API error: Timeout - {0}")]
    /// Qwen timed out while processing the request.
    TimeoutError(String),

    #[error("Qwen API error: Rewrite failed - {0}")]
    /// Qwen failed to rewrite the request.
    RewriteFailedError(String),

    #[error("Qwen API error: Retrieval failed - {0}")]
    /// Qwen failed to retrieve required data.
    RetrievalFailedError(String),

    #[error("Qwen API error: Application process failed - {0}")]
    /// Application-level request processing failed.
    AppProcessFailedError(String),

    #[error("Qwen API error: Model service failed - {0}")]
    /// The model service failed while processing the request.
    ModelServiceFailedError(String),

    #[error("Qwen API error: Plugin invocation failed - {0}")]
    /// A plugin invoked by Qwen failed.
    InvokePluginFailedError(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::QwenError;

    #[test]
    fn qwen_caller_errors_have_diagnostic_codes() {
        let cases = [
            (
                QwenError::InvalidParameterError("bad parameter".to_owned()),
                "langchainx::llm::qwen::invalid_parameter_error",
                "inspect the model, messages, and generation parameters",
            ),
            (
                QwenError::InvalidApiKeyError("invalid key".to_owned()),
                "langchainx::llm::qwen::invalid_api_key_error",
                "verify the DASHSCOPE_API_KEY credential",
            ),
            (
                QwenError::BillingError("billing blocked".to_owned()),
                "langchainx::llm::qwen::billing_error",
                "review the DashScope account billing status",
            ),
            (
                QwenError::MismatchedModelError("wrong model".to_owned()),
                "langchainx::llm::qwen::mismatched_model_error",
                "select a model compatible with the requested operation",
            ),
            (
                QwenError::DuplicateCustomIdError("duplicate".to_owned()),
                "langchainx::llm::qwen::duplicate_custom_id_error",
                "use a unique custom request identifier",
            ),
            (
                QwenError::PrepaidBillOverdueError("overdue".to_owned()),
                "langchainx::llm::qwen::prepaid_bill_overdue_error",
                "settle the prepaid balance or add account credit",
            ),
            (
                QwenError::PostpaidBillOverdueError("overdue".to_owned()),
                "langchainx::llm::qwen::postpaid_bill_overdue_error",
                "settle the outstanding postpaid invoice",
            ),
            (
                QwenError::CommodityNotPurchasedError("not purchased".to_owned()),
                "langchainx::llm::qwen::commodity_not_purchased_error",
                "purchase or enable the requested model service",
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
