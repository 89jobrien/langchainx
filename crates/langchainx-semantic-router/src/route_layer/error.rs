//! Errors produced while configuring and executing semantic routes.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

use langchainx_chain::ChainError;
use langchainx_chain::language_models::LLMError;
use langchainx_embedding::EmbedderError;
use serde_json::Error as SerdeJsonError;

use crate::IndexError;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while constructing a route definition.
pub enum RouterBuilderError {
    #[error(
        "Invalid Router configuration: at least one of utterances or embedding must be provided, \
         and utterances cannot be an empty vector."
    )]
    #[diagnostic(
        code(langchainx::semantic_router::router_builder::invalid_configuration),
        help("provide at least one utterance or a precomputed embedding")
    )]
    /// Neither usable utterances nor precomputed embeddings were supplied.
    InvalidConfiguration,
}

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while building a route layer.
pub enum RouteLayerBuilderError {
    #[error("Route layer should have an embedder")]
    #[diagnostic(
        code(langchainx::semantic_router::route_layer_builder::missing_embedder),
        help("configure an embedder before building the route layer")
    )]
    /// No embedder was configured.
    MissingEmbedder,

    #[error("Route layer should have an LLM")]
    #[diagnostic(
        code(langchainx::semantic_router::route_layer_builder::missing_llm),
        help("configure a language model before building the route layer")
    )]
    /// No language model was configured.
    MissingLLM,

    #[error("Missing Index")]
    #[diagnostic(
        code(langchainx::semantic_router::route_layer_builder::missing_index),
        help("configure a route index before building the route layer")
    )]
    /// No route index was configured.
    MissingIndex,

    #[error("Route layer error: {0}")]
    #[diagnostic(transparent)]
    /// Route-layer initialization failed.
    RouteLayerError(#[from] RouteLayerError),

    #[error("Index error: {0}")]
    #[diagnostic(transparent)]
    /// Initial route indexing failed.
    IndexError(#[from] IndexError),

    #[error("Embedding error: {0}")]
    #[diagnostic(transparent)]
    /// Initial route embedding failed.
    EmbeddingError(#[from] EmbedderError),

    #[error("Chain error: {0}")]
    #[diagnostic(transparent)]
    /// The tool-input chain could not be built or invoked.
    ChainError(#[from] ChainError),
}

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while updating or querying a route layer.
pub enum RouteLayerError {
    #[error("Embedding error: {0}")]
    #[diagnostic(transparent)]
    /// Query or route embedding failed.
    EmbeddingError(#[from] EmbedderError),

    #[error("Index error: {0}")]
    #[diagnostic(transparent)]
    /// An index operation failed.
    IndexError(#[from] IndexError),

    #[error("LLM error: {0}")]
    #[diagnostic(transparent)]
    /// A direct language-model operation failed.
    LLMError(#[from] LLMError),

    #[error("Serialization error: {0}")]
    #[diagnostic(
        code(langchainx::semantic_router::route_layer::serialization_error),
        help("verify the route tool input contains valid JSON values")
    )]
    /// Tool input serialization or deserialization failed.
    SerializationError(#[from] SerdeJsonError),

    #[error("Chain error: {0}")]
    #[diagnostic(transparent)]
    /// Tool-input chain execution failed.
    ChainError(#[from] ChainError),
}

#[cfg(test)]
mod tests {
    use langchainx_chain::{ChainError, language_models::LLMError};
    use langchainx_diagnostics::Diagnostic;
    use langchainx_embedding::EmbedderError;

    use super::{RouteLayerBuilderError, RouteLayerError, RouterBuilderError};
    use crate::IndexError;

    #[test]
    fn builder_errors_expose_diagnostic_metadata() {
        let cases: Vec<(Box<dyn Diagnostic>, &str)> = vec![
            (
                Box::new(RouterBuilderError::InvalidConfiguration),
                "langchainx::semantic_router::router_builder::invalid_configuration",
            ),
            (
                Box::new(RouteLayerBuilderError::MissingEmbedder),
                "langchainx::semantic_router::route_layer_builder::missing_embedder",
            ),
            (
                Box::new(RouteLayerBuilderError::MissingLLM),
                "langchainx::semantic_router::route_layer_builder::missing_llm",
            ),
            (
                Box::new(RouteLayerBuilderError::MissingIndex),
                "langchainx::semantic_router::route_layer_builder::missing_index",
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
    fn route_layer_errors_forward_diagnostics() {
        let serde_error =
            serde_json::from_str::<serde_json::Value>("{").expect_err("incomplete JSON must fail");
        let cases = [
            (
                RouteLayerError::EmbeddingError(EmbedderError::FastEmbedError(
                    "model unavailable".to_owned(),
                )),
                "langchainx::embedding::fast_embed_error",
            ),
            (
                RouteLayerError::IndexError(IndexError::RouterNotFound("weather".to_owned())),
                "langchainx::semantic_router::index::route_not_found",
            ),
            (
                RouteLayerError::LLMError(LLMError::OtherError("provider failed".to_owned())),
                "langchainx::llm::other_error",
            ),
            (
                RouteLayerError::SerializationError(serde_error),
                "langchainx::semantic_router::route_layer::serialization_error",
            ),
            (
                RouteLayerError::ChainError(ChainError::UnsupportedOperation {
                    operation: "stream",
                }),
                "langchainx::chain::unsupported_operation",
            ),
        ];

        for (error, expected_code) in cases {
            assert_eq!(
                error.code().map(|code| code.to_string()).as_deref(),
                Some(expected_code)
            );
            assert!(error.help().is_some());
        }
    }
}
