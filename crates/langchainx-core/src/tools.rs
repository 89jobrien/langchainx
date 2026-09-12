//! Traits and errors for tools that agents can call.
use async_trait::async_trait;
use langchainx_diagnostics::{Diagnostic, miette};
use serde_json::{Value, json};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while parsing input or executing a tool.
pub enum ToolError {
    #[error("invalid input: {0}")]
    #[diagnostic(
        code(langchainx::tool::invalid_input),
        help("provide input matching the tool's JSON schema")
    )]
    /// The supplied input does not satisfy the tool's requirements.
    InvalidInput(String),
    #[error("execution failed: {0}")]
    #[diagnostic(
        code(langchainx::tool::execution_failed),
        help("inspect the tool configuration and retry the operation")
    )]
    /// The tool could not complete its operation.
    ExecutionFailed(String),
    #[error(transparent)]
    #[diagnostic(
        code(langchainx::tool::other),
        help("inspect the underlying error source")
    )]
    /// An error from the tool's underlying implementation.
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

#[async_trait]
/// Defines a callable tool that agents can inspect and execute.
pub trait Tool: Send + Sync {
    /// Returns the name exposed to agents.
    fn name(&self) -> String;
    /// Describes what the tool does and when to use it.
    fn description(&self) -> String;

    /// Returns the JSON Schema for arguments accepted by the tool.
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "input": {
                    "type": "string",
                    "description": self.description()
                }
            },
            "required": ["input"]
        })
    }

    /// Parses a string input and executes the tool.
    async fn call(&self, input: &str) -> Result<String, ToolError> {
        let input = self.parse_input(input).await;
        self.run(input).await
    }

    /// Executes the tool with parsed JSON input.
    async fn run(&self, input: Value) -> Result<String, ToolError>;

    /// Converts a string input into the JSON value accepted by [`Tool::run`].
    async fn parse_input(&self, input: &str) -> Value {
        log::info!("Using default implementation: {}", input);
        match serde_json::from_str::<Value>(input) {
            Ok(input) => {
                if let Some(s) = input["input"].as_str() {
                    Value::String(s.to_string())
                } else {
                    Value::String(input.to_string())
                }
            }
            Err(_) => Value::String(input.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::ToolError;

    #[test]
    fn tool_errors_expose_stable_diagnostic_codes() {
        let cases = [
            (
                ToolError::InvalidInput("missing query".to_owned()),
                "langchainx::tool::invalid_input",
                "provide input matching the tool's JSON schema",
            ),
            (
                ToolError::ExecutionFailed("timeout".to_owned()),
                "langchainx::tool::execution_failed",
                "inspect the tool configuration and retry the operation",
            ),
            (
                ToolError::Other(Box::new(std::io::Error::other("transport failed"))),
                "langchainx::tool::other",
                "inspect the underlying error source",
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
