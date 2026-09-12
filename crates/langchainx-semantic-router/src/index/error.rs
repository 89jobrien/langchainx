//! Errors produced by semantic route indexes.
use langchainx_diagnostics::{Diagnostic, miette};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors produced while storing or retrieving routes.
pub enum IndexError {
    #[error("No Emedding on Route: {0}")]
    #[diagnostic(
        code(langchainx::semantic_router::index::missing_embedding),
        help("generate and attach embeddings before adding the route to the index")
    )]
    /// A route did not contain embedding vectors.
    MissingEmbedding(String),

    #[error("Error: {0}")]
    #[diagnostic(
        code(langchainx::semantic_router::index::other_error),
        help("inspect the semantic index operation and stored route data")
    )]
    /// An index-specific error not represented by another variant.
    OtherError(String),

    #[error("No Route found: {0}")]
    #[diagnostic(
        code(langchainx::semantic_router::index::route_not_found),
        help("verify the route name exists in the semantic index")
    )]
    /// No route exists with the requested name.
    RouterNotFound(String),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::IndexError;

    #[test]
    fn index_errors_expose_diagnostic_metadata() {
        let cases = [
            (
                IndexError::MissingEmbedding("weather".to_owned()),
                "langchainx::semantic_router::index::missing_embedding",
            ),
            (
                IndexError::OtherError("index unavailable".to_owned()),
                "langchainx::semantic_router::index::other_error",
            ),
            (
                IndexError::RouterNotFound("weather".to_owned()),
                "langchainx::semantic_router::index::route_not_found",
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
