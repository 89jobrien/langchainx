//! Errors returned by vector stores and their dependencies.
use langchainx_diagnostics::{Diagnostic, miette};
use langchainx_embedding::embedding::EmbedderError;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while embedding, serializing, connecting, or querying vector data.
pub enum VectorStoreError {
    #[error("Embedding error: {0}")]
    #[diagnostic(transparent)]
    /// The configured embedder failed.
    EmbedderError(#[from] EmbedderError),

    #[error("Serialization error: {0}")]
    #[diagnostic(
        code(langchainx::vector_store::serde_json_error),
        help("verify the vector payload and metadata contain valid JSON values")
    )]
    /// Document metadata or payload JSON could not be serialized or decoded.
    SerdeJsonError(#[from] serde_json::Error),

    #[error("Connection error: {0}")]
    #[diagnostic(
        code(langchainx::vector_store::connection_error),
        help("verify the vector store endpoint, credentials, and network connectivity")
    )]
    /// A backend connection or request failed.
    ConnectionError(String),

    #[error("Not found: {0}")]
    #[diagnostic(
        code(langchainx::vector_store::not_found),
        help("verify the requested collection, index, or document identifier")
    )]
    /// The requested vector-store resource does not exist.
    NotFound(String),

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::vector_store::other_error),
        help("inspect the vector store operation and backend configuration")
    )]
    /// A backend-specific operation failed for another reason.
    OtherError(String),
}

#[cfg(any(feature = "postgres", feature = "sqlite-vss", feature = "sqlite-vec"))]
impl From<sqlx::Error> for VectorStoreError {
    fn from(e: sqlx::Error) -> Self {
        VectorStoreError::ConnectionError(e.to_string())
    }
}

#[cfg(feature = "qdrant")]
impl From<qdrant_client::QdrantError> for VectorStoreError {
    fn from(e: qdrant_client::QdrantError) -> Self {
        VectorStoreError::ConnectionError(e.to_string())
    }
}

#[cfg(feature = "opensearch")]
impl From<opensearch::Error> for VectorStoreError {
    fn from(e: opensearch::Error) -> Self {
        VectorStoreError::ConnectionError(e.to_string())
    }
}

#[cfg(feature = "surrealdb")]
impl From<surrealdb::Error> for VectorStoreError {
    fn from(e: surrealdb::Error) -> Self {
        VectorStoreError::ConnectionError(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;
    use langchainx_embedding::embedding::EmbedderError;

    use super::VectorStoreError;

    #[test]
    fn vector_store_errors_expose_diagnostic_metadata() {
        let serde_error =
            serde_json::from_str::<serde_json::Value>("{").expect_err("incomplete JSON must fail");
        let cases = [
            (
                VectorStoreError::EmbedderError(EmbedderError::FastEmbedError(
                    "model unavailable".to_owned(),
                )),
                "langchainx::embedding::fast_embed_error",
            ),
            (
                VectorStoreError::SerdeJsonError(serde_error),
                "langchainx::vector_store::serde_json_error",
            ),
            (
                VectorStoreError::ConnectionError("backend unavailable".to_owned()),
                "langchainx::vector_store::connection_error",
            ),
            (
                VectorStoreError::NotFound("collection".to_owned()),
                "langchainx::vector_store::not_found",
            ),
            (
                VectorStoreError::OtherError("query failed".to_owned()),
                "langchainx::vector_store::other_error",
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
