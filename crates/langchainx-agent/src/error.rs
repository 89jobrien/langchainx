//! Errors produced while building and running agents.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

use langchainx_chain::ChainError;
use langchainx_llm::language_models::LLMError;
use langchainx_prompt::PromptError;

#[derive(Debug, Diagnostic, Error)]
/// An error produced by agent construction, planning, or tool execution.
pub enum AgentError {
    #[error("LLM error: {0}")]
    #[diagnostic(transparent)]
    /// The configured language model failed.
    LLMError(#[from] LLMError),

    #[error("Chain error: {0}")]
    #[diagnostic(transparent)]
    /// An underlying chain failed.
    ChainError(#[from] ChainError),

    #[error("Prompt error: {0}")]
    #[diagnostic(transparent)]
    /// Prompt formatting or rendering failed.
    PromptError(#[from] PromptError),

    #[error("Tool error: {0}")]
    #[diagnostic(
        code(langchainx::agent::tool_error),
        help("verify the requested tool exists and accepts the supplied input")
    )]
    /// A requested tool was unavailable or failed to run.
    ToolError(String),

    #[error("Missing Object On Builder: {0}")]
    #[diagnostic(
        code(langchainx::agent::missing_object),
        help("configure every required agent builder component")
    )]
    /// A required builder component was not configured.
    MissingObject(String),

    #[error("Missing input variable: {0}")]
    #[diagnostic(
        code(langchainx::agent::missing_input_variable),
        help("provide every input variable required by the agent prompt")
    )]
    /// An input required by the agent prompt was not provided.
    MissingInputVariable(String),

    #[error("Serde json error: {0}")]
    #[diagnostic(
        code(langchainx::agent::serde_json_error),
        help("verify agent state and model output contain valid JSON")
    )]
    /// Agent state or model output contained invalid JSON.
    SerdeJsonError(#[from] serde_json::Error),

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::agent::other_error),
        help("inspect the agent plan and execution context")
    )]
    /// An agent-specific failure not represented by another variant.
    OtherError(String),
}

impl From<AgentError> for langchainx_core::LangChainError {
    fn from(e: AgentError) -> Self {
        let error: Box<dyn std::error::Error + Send + Sync> = Box::new(e);
        langchainx_core::LangChainError::Agent(error.into())
    }
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::AgentError;

    #[test]
    fn agent_errors_expose_diagnostic_metadata() {
        let serde_error =
            serde_json::from_str::<serde_json::Value>("{").expect_err("incomplete JSON must fail");
        let cases = [
            (
                AgentError::ToolError("failed".into()),
                "langchainx::agent::tool_error",
            ),
            (
                AgentError::MissingObject("llm".into()),
                "langchainx::agent::missing_object",
            ),
            (
                AgentError::MissingInputVariable("input".into()),
                "langchainx::agent::missing_input_variable",
            ),
            (
                AgentError::SerdeJsonError(serde_error),
                "langchainx::agent::serde_json_error",
            ),
            (
                AgentError::OtherError("failed".into()),
                "langchainx::agent::other_error",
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
