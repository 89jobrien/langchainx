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
    #[diagnostic(
        code(langchainx::llm::qwen::network_error),
        help("verify network connectivity and retry the request")
    )]
    /// A network operation failed.
    NetworkError(String),

    #[error("Qwen API error: Model Unavailable - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::model_unavailable_error),
        help("retry later or select an available model")
    )]
    /// The requested model was temporarily unavailable.
    ModelUnavailableError(String),

    #[error("Qwen API error: Rate limit exceeded - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::model_serving_error),
        help("retry the model request with backoff")
    )]
    /// The model-serving service rejected or failed the request.
    ModelServingError(String),

    #[error("Qwen API error: Internal error - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::internal_error),
        help("retry later and inspect DashScope service status")
    )]
    /// Qwen reported an internal error.
    InternalError(String),

    #[error("Qwen API error: System error - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::system_error),
        help("retry later and inspect DashScope service status")
    )]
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
    #[diagnostic(
        code(langchainx::llm::qwen::model_not_found_error),
        help("verify the model identifier and account access")
    )]
    /// The requested model could not be found.
    ModelNotFoundError(String),

    #[error("Qwen API error: Connection error - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::api_connection_error),
        help("verify the API endpoint and network connectivity, then retry")
    )]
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
    #[diagnostic(
        code(langchainx::llm::qwen::internal_algorithm_error),
        help("retry later and report the failure if it persists")
    )]
    /// Qwen's internal inference algorithm failed.
    InternalAlgorithmError(String),

    #[error("Qwen API error: Timeout - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::timeout_error),
        help("retry with backoff or reduce the request workload")
    )]
    /// Qwen timed out while processing the request.
    TimeoutError(String),

    #[error("Qwen API error: Rewrite failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::rewrite_failed_error),
        help("inspect the rewrite input and application configuration")
    )]
    /// Qwen failed to rewrite the request.
    RewriteFailedError(String),

    #[error("Qwen API error: Retrieval failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::retrieval_failed_error),
        help("verify the retrieval source and application configuration")
    )]
    /// Qwen failed to retrieve required data.
    RetrievalFailedError(String),

    #[error("Qwen API error: Application process failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::app_process_failed_error),
        help("inspect the application input and processing configuration")
    )]
    /// Application-level request processing failed.
    AppProcessFailedError(String),

    #[error("Qwen API error: Model service failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::model_service_failed_error),
        help("retry the model service request with backoff")
    )]
    /// The model service failed while processing the request.
    ModelServiceFailedError(String),

    #[error("Qwen API error: Plugin invocation failed - {0}")]
    #[diagnostic(
        code(langchainx::llm::qwen::invoke_plugin_failed_error),
        help("verify the plugin configuration and input")
    )]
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

    #[test]
    fn qwen_service_errors_have_diagnostic_codes() {
        let cases = [
            (
                QwenError::NetworkError("network".to_owned()),
                "langchainx::llm::qwen::network_error",
                "verify network connectivity and retry the request",
            ),
            (
                QwenError::ModelUnavailableError("unavailable".to_owned()),
                "langchainx::llm::qwen::model_unavailable_error",
                "retry later or select an available model",
            ),
            (
                QwenError::ModelServingError("serving".to_owned()),
                "langchainx::llm::qwen::model_serving_error",
                "retry the model request with backoff",
            ),
            (
                QwenError::InternalError("internal".to_owned()),
                "langchainx::llm::qwen::internal_error",
                "retry later and inspect DashScope service status",
            ),
            (
                QwenError::SystemError("system".to_owned()),
                "langchainx::llm::qwen::system_error",
                "retry later and inspect DashScope service status",
            ),
            (
                QwenError::APIConnectionError("connection".to_owned()),
                "langchainx::llm::qwen::api_connection_error",
                "verify the API endpoint and network connectivity, then retry",
            ),
            (
                QwenError::InternalAlgorithmError("algorithm".to_owned()),
                "langchainx::llm::qwen::internal_algorithm_error",
                "retry later and report the failure if it persists",
            ),
            (
                QwenError::ModelServiceFailedError("service".to_owned()),
                "langchainx::llm::qwen::model_service_failed_error",
                "retry the model service request with backoff",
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

    #[test]
    fn qwen_workflow_errors_have_diagnostic_codes() {
        let cases = [
            (
                QwenError::ModelNotFoundError("missing".to_owned()),
                "langchainx::llm::qwen::model_not_found_error",
                "verify the model identifier and account access",
            ),
            (
                QwenError::TimeoutError("timeout".to_owned()),
                "langchainx::llm::qwen::timeout_error",
                "retry with backoff or reduce the request workload",
            ),
            (
                QwenError::RewriteFailedError("rewrite".to_owned()),
                "langchainx::llm::qwen::rewrite_failed_error",
                "inspect the rewrite input and application configuration",
            ),
            (
                QwenError::RetrievalFailedError("retrieval".to_owned()),
                "langchainx::llm::qwen::retrieval_failed_error",
                "verify the retrieval source and application configuration",
            ),
            (
                QwenError::AppProcessFailedError("application".to_owned()),
                "langchainx::llm::qwen::app_process_failed_error",
                "inspect the application input and processing configuration",
            ),
            (
                QwenError::InvokePluginFailedError("plugin".to_owned()),
                "langchainx::llm::qwen::invoke_plugin_failed_error",
                "verify the plugin configuration and input",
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
