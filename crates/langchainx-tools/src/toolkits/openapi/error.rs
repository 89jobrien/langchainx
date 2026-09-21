//! Diagnostic errors for OpenAPI validation, policy, transport, and execution failures.

use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

/// Errors produced while validating or executing an OpenAPI toolkit.
#[derive(Debug, Diagnostic, Error)]
#[non_exhaustive]
pub enum OpenApiToolkitError {
    /// The specification is malformed or exceeds a validation bound.
    #[error("invalid OpenAPI specification: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::invalid_specification),
        help("provide a valid bounded OpenAPI document")
    )]
    InvalidSpecification(String),
    /// The specification uses a construct this adapter cannot serialize safely.
    #[error("unsupported OpenAPI construct: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::unsupported_construct),
        help("replace the construct with a supported OpenAPI schema")
    )]
    UnsupportedConstruct(String),
    /// No server URL is available for an operation.
    #[error("OpenAPI operation has no server")]
    #[diagnostic(
        code(langchainx::tools::openapi::missing_server),
        help("define a server URL for the operation or specification")
    )]
    MissingServer,
    /// An operation does not define the required operation identifier.
    #[error("OpenAPI operation {method} {path} has no operationId")]
    #[diagnostic(
        code(langchainx::tools::openapi::missing_operation_id),
        help("assign a unique operationId to every exposed operation")
    )]
    MissingOperationId {
        /// Canonical HTTP method.
        method: String,
        /// Specification path template.
        path: String,
    },
    /// Two operation identifiers normalize to the same tool name.
    #[error("duplicate OpenAPI tool name: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::duplicate_tool_name),
        help("use operation IDs that normalize to unique tool names")
    )]
    DuplicateToolName(String),
    /// Tool arguments do not match the generated schema.
    #[error("invalid OpenAPI arguments: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::invalid_arguments),
        help("provide arguments matching the generated operation schema")
    )]
    InvalidArguments(String),
    /// Toolkit construction omitted an execution policy.
    #[error("an explicit operation policy is required")]
    #[diagnostic(
        code(langchainx::tools::openapi::missing_operation_policy),
        help("configure an explicit operation authorization policy")
    )]
    MissingOperationPolicy,
    /// The operation policy denied a mutating request.
    #[error("mutating OpenAPI operation denied: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::mutating_operation_denied),
        help("authorize the mutation explicitly or use a read-only operation")
    )]
    MutatingOperationDenied(String),
    /// The egress policy denied the target origin.
    #[error("HTTP egress denied: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::egress_denied),
        help("authorize the target origin in the HTTP egress policy")
    )]
    EgressDenied(String),
    /// A caller attempted to set a transport-controlled or credential header.
    #[error("protected HTTP header: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::protected_header),
        help("remove transport-controlled and credential headers from arguments")
    )]
    ProtectedHeader(String),
    /// The serialized request exceeds its configured byte bound.
    #[error("HTTP request exceeds {limit} bytes")]
    #[diagnostic(
        code(langchainx::tools::openapi::request_too_large),
        help("reduce the request payload or increase the bounded request limit")
    )]
    RequestTooLarge {
        /// Configured byte bound.
        limit: usize,
    },
    /// The response exceeds its configured byte bound.
    #[error("HTTP response exceeds {limit} bytes")]
    #[diagnostic(
        code(langchainx::tools::openapi::response_too_large),
        help("reduce the response or increase the bounded response limit")
    )]
    ResponseTooLarge {
        /// Configured byte bound.
        limit: usize,
    },
    /// The complete policy and HTTP operation exceeded its deadline.
    #[error("OpenAPI operation timed out")]
    #[diagnostic(
        code(langchainx::tools::openapi::timeout),
        help("retry the operation or increase its configured timeout")
    )]
    Timeout,
    /// The HTTP adapter failed without exposing response data.
    #[error("HTTP transport failed: {0}")]
    #[diagnostic(
        code(langchainx::tools::openapi::transport),
        help("verify the endpoint, TLS configuration, and network connectivity")
    )]
    Transport(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::OpenApiToolkitError;

    #[test]
    fn openapi_errors_have_unique_diagnostic_codes() {
        let cases = [
            OpenApiToolkitError::InvalidSpecification("invalid".into()),
            OpenApiToolkitError::UnsupportedConstruct("callback".into()),
            OpenApiToolkitError::MissingServer,
            OpenApiToolkitError::MissingOperationId {
                method: "GET".into(),
                path: "/items".into(),
            },
            OpenApiToolkitError::DuplicateToolName("items".into()),
            OpenApiToolkitError::InvalidArguments("missing id".into()),
            OpenApiToolkitError::MissingOperationPolicy,
            OpenApiToolkitError::MutatingOperationDenied("POST /items".into()),
            OpenApiToolkitError::EgressDenied("example.com".into()),
            OpenApiToolkitError::ProtectedHeader("authorization".into()),
            OpenApiToolkitError::RequestTooLarge { limit: 1024 },
            OpenApiToolkitError::ResponseTooLarge { limit: 2048 },
            OpenApiToolkitError::Timeout,
            OpenApiToolkitError::Transport("connection failed".into()),
        ];

        let mut codes = std::collections::HashSet::new();
        for error in cases {
            let code = error.code().expect("diagnostic code").to_string();
            assert!(codes.insert(code), "diagnostic codes must be unique");
            assert!(error.help().is_some());
        }
    }
}
