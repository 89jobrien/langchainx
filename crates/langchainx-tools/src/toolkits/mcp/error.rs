//! Diagnostic errors for MCP clients, protocol handling, limits, and toolkit validation.

use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

/// Errors produced by an MCP transport or protocol peer.
#[derive(Clone, Debug, Diagnostic, Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum McpClientError {
    /// The configured process could not be launched safely.
    #[error("MCP launch failed: {0}")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::launch),
        help("verify the MCP command, executable path, and working directory")
    )]
    Launch(String),
    /// The peer sent an invalid or rejected protocol message.
    #[error("MCP protocol failure: {0}")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::protocol),
        help("verify the peer implements the expected MCP protocol version")
    )]
    Protocol(String),
    /// A bounded operation exceeded its deadline.
    #[error("MCP operation timed out")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::timeout),
        help("retry the operation or increase the configured MCP timeout")
    )]
    Timeout,
    /// A complete inbound or outbound frame exceeded its byte bound.
    #[error("MCP message exceeds {limit} bytes")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::message_too_large),
        help("reduce the MCP payload size or increase the bounded frame limit")
    )]
    MessageTooLarge {
        /// Configured frame limit.
        limit: usize,
    },
    /// The peer or client has closed the connection.
    #[error("MCP client disconnected")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::disconnected),
        help("restart the MCP peer and establish a new client connection")
    )]
    Disconnected,
    /// The monotonically increasing request identifier cannot advance safely.
    #[error("MCP request identifier exhausted")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::request_id_exhausted),
        help("create a new MCP client to reset request identifier allocation")
    )]
    RequestIdExhausted,
    /// A request identifier was already registered as pending.
    #[error("MCP request identifier collision")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::request_id_collision),
        help("retry with a new MCP client and inspect concurrent request handling")
    )]
    RequestIdCollision,
    /// A configured limit is zero or exceeds the library ceiling.
    #[error("invalid MCP limit: {field}")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::invalid_limits),
        help("configure every MCP limit within its documented nonzero bounds")
    )]
    InvalidLimits {
        /// Name of the invalid limit field.
        field: &'static str,
    },
    /// Too many cancelled requests are awaiting possible late responses.
    #[error("MCP cancellation tracking exceeds {limit} request IDs")]
    #[diagnostic(
        code(langchainx::tools::mcp::client::cancellation_limit_exceeded),
        help("allow cancelled requests to drain or increase the bounded cancellation limit")
    )]
    CancellationLimitExceeded {
        /// Configured cancellation tombstone limit.
        limit: usize,
    },
}

/// Errors produced while validating and constructing an MCP toolkit.
#[derive(Debug, Diagnostic, Error)]
#[non_exhaustive]
pub enum McpToolkitError {
    /// Tool discovery failed at the client boundary.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Client(#[from] McpClientError),
    /// Two server names normalize to the same exposed tool name.
    #[error("duplicate MCP tool name: {0}")]
    #[diagnostic(
        code(langchainx::tools::mcp::toolkit::duplicate_tool_name),
        help("configure unique MCP tool names after prefix normalization")
    )]
    DuplicateToolName(String),
    /// A tool schema is unsafe or unsupported.
    #[error("invalid MCP tool schema: {0}")]
    #[diagnostic(
        code(langchainx::tools::mcp::toolkit::invalid_tool_schema),
        help("provide a bounded object schema with supported MCP parameter types")
    )]
    InvalidToolSchema(String),
    /// Discovery returned more tools than permitted.
    #[error("MCP discovery exceeds {limit} tools")]
    #[diagnostic(
        code(langchainx::tools::mcp::toolkit::too_many_tools),
        help("reduce discovered tools or increase the configured bounded tool limit")
    )]
    TooManyTools {
        /// Configured tool count limit.
        limit: usize,
    },
    /// A discovery cursor was empty or repeated.
    #[error("MCP discovery cursor loop")]
    #[diagnostic(
        code(langchainx::tools::mcp::toolkit::cursor_loop),
        help("fix the MCP server pagination cursor sequence")
    )]
    CursorLoop,
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::{McpClientError, McpToolkitError};

    #[test]
    fn mcp_client_errors_expose_diagnostic_metadata() {
        let cases = [
            (
                McpClientError::Launch("spawn_failed".to_owned()),
                "langchainx::tools::mcp::client::launch",
            ),
            (
                McpClientError::Protocol("malformed_json".to_owned()),
                "langchainx::tools::mcp::client::protocol",
            ),
            (
                McpClientError::Timeout,
                "langchainx::tools::mcp::client::timeout",
            ),
            (
                McpClientError::MessageTooLarge { limit: 1024 },
                "langchainx::tools::mcp::client::message_too_large",
            ),
            (
                McpClientError::Disconnected,
                "langchainx::tools::mcp::client::disconnected",
            ),
            (
                McpClientError::RequestIdExhausted,
                "langchainx::tools::mcp::client::request_id_exhausted",
            ),
            (
                McpClientError::RequestIdCollision,
                "langchainx::tools::mcp::client::request_id_collision",
            ),
            (
                McpClientError::InvalidLimits {
                    field: "request_timeout",
                },
                "langchainx::tools::mcp::client::invalid_limits",
            ),
            (
                McpClientError::CancellationLimitExceeded { limit: 32 },
                "langchainx::tools::mcp::client::cancellation_limit_exceeded",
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

    #[test]
    fn mcp_toolkit_errors_forward_diagnostics() {
        let cases = [
            (
                McpToolkitError::Client(McpClientError::Timeout),
                "langchainx::tools::mcp::client::timeout",
            ),
            (
                McpToolkitError::DuplicateToolName("search".to_owned()),
                "langchainx::tools::mcp::toolkit::duplicate_tool_name",
            ),
            (
                McpToolkitError::InvalidToolSchema("missing type".to_owned()),
                "langchainx::tools::mcp::toolkit::invalid_tool_schema",
            ),
            (
                McpToolkitError::TooManyTools { limit: 32 },
                "langchainx::tools::mcp::toolkit::too_many_tools",
            ),
            (
                McpToolkitError::CursorLoop,
                "langchainx::tools::mcp::toolkit::cursor_loop",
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
