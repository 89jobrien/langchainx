//! Errors returned by embedding providers.
use async_openai::error::OpenAIError;
use langchainx_diagnostics::{Diagnostic, miette};
#[cfg(feature = "mistralai")]
use mistralai_client::v1::error::{ApiError, ClientError};
#[cfg(feature = "ollama")]
use ollama_rs::error::OllamaError;
use reqwest::{Error as ReqwestError, StatusCode};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
/// Errors that can occur while configuring or requesting embeddings.
pub enum EmbedderError {
    #[error("Network request failed: {0}")]
    #[diagnostic(
        code(langchainx::embedding::request_error),
        help("verify the embedding provider endpoint and network connectivity")
    )]
    /// An HTTP request failed before a provider response was received.
    RequestError(#[from] ReqwestError),

    #[error("OpenAI error: {0}")]
    #[diagnostic(
        code(langchainx::embedding::open_ai_error),
        help("inspect the OpenAI embedding request and client configuration")
    )]
    /// The OpenAI client returned an error.
    OpenAIError(#[from] OpenAIError),

    #[error("URL parsing error: {0}")]
    #[diagnostic(
        code(langchainx::embedding::url_parse_error),
        help("configure a valid absolute embedding provider URL")
    )]
    /// A provider URL could not be parsed.
    UrlParseError(#[from] url::ParseError),

    #[error("HTTP error: {status_code} {error_message}")]
    #[diagnostic(
        code(langchainx::embedding::http_error),
        help("inspect the provider status and correct the embedding request")
    )]
    /// A provider returned an unsuccessful HTTP response.
    HttpError {
        /// The HTTP response status.
        status_code: StatusCode,
        /// The provider's error message.
        error_message: String,
    },

    #[error("FastEmbed error: {0}")]
    #[diagnostic(
        code(langchainx::embedding::fast_embed_error),
        help("verify the local embedding model and input configuration")
    )]
    /// The local FastEmbed model failed to initialize or embed input.
    FastEmbedError(String),

    #[cfg(feature = "ollama")]
    #[error("Ollama error: {0}")]
    #[diagnostic(
        code(langchainx::embedding::ollama_error),
        help("verify the Ollama endpoint and requested local embedding model")
    )]
    /// The Ollama client returned an error.
    OllamaError(#[from] OllamaError),

    #[cfg(feature = "mistralai")]
    #[error("MistralAI Client error: {0}")]
    #[diagnostic(
        code(langchainx::embedding::mistral_ai_client_error),
        help("configure a valid Mistral API key and client settings")
    )]
    /// The Mistral AI client could not be configured.
    MistralAIClientError(#[from] ClientError),

    #[cfg(feature = "mistralai")]
    #[error("MistralAI API error: {0}")]
    #[diagnostic(
        code(langchainx::embedding::mistral_ai_api_error),
        help("inspect the Mistral embedding request and retry if appropriate")
    )]
    /// The Mistral AI API returned an error.
    MistralAIApiError(#[from] ApiError),
}

#[cfg(test)]
mod tests {
    use langchainx_diagnostics::Diagnostic;

    use super::EmbedderError;

    #[test]
    fn base_embedder_errors_expose_diagnostic_metadata() {
        let request_error = reqwest::Client::new()
            .get("://invalid")
            .build()
            .expect_err("invalid URL must fail");
        let url_error = url::Url::parse("://invalid").expect_err("invalid URL must fail");
        let cases = [
            (
                EmbedderError::RequestError(request_error),
                "langchainx::embedding::request_error",
            ),
            (
                EmbedderError::OpenAIError(async_openai::error::OpenAIError::InvalidArgument(
                    "invalid dimensions".to_owned(),
                )),
                "langchainx::embedding::open_ai_error",
            ),
            (
                EmbedderError::UrlParseError(url_error),
                "langchainx::embedding::url_parse_error",
            ),
            (
                EmbedderError::HttpError {
                    status_code: reqwest::StatusCode::BAD_REQUEST,
                    error_message: "invalid request".to_owned(),
                },
                "langchainx::embedding::http_error",
            ),
            (
                EmbedderError::FastEmbedError("model unavailable".to_owned()),
                "langchainx::embedding::fast_embed_error",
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

    #[cfg(all(feature = "ollama", feature = "mistralai"))]
    #[test]
    fn optional_embedder_errors_expose_diagnostic_metadata() {
        let cases = [
            (
                EmbedderError::OllamaError(ollama_rs::error::OllamaError::from(
                    "model unavailable".to_owned(),
                )),
                "langchainx::embedding::ollama_error",
            ),
            (
                EmbedderError::MistralAIClientError(
                    mistralai_client::v1::error::ClientError::MissingApiKey,
                ),
                "langchainx::embedding::mistral_ai_client_error",
            ),
            (
                EmbedderError::MistralAIApiError(mistralai_client::v1::error::ApiError {
                    message: "rate limited".to_owned(),
                }),
                "langchainx::embedding::mistral_ai_api_error",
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
