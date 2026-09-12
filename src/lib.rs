//! Unified facade for the langchainx agents, chains, models, prompts, and integrations.
//!
//! # Diagnostic boundaries
//!
//! Component crates return typed errors implementing [`diagnostics::Diagnostic`]. Composite
//! errors preserve their inner diagnostic metadata, and only application boundaries convert
//! errors into rendered reports. Raw provider output, URLs, and other source text must pass
//! through [`diagnostics::DiagnosticSourceSanitizer`] before attachment.
//!
//! ```
//! use langchainx::{diagnostics::DiagnosticResultExt, tools::ToolError};
//!
//! fn validate_input(input: &str) -> Result<(), ToolError> {
//!     if input.is_empty() {
//!         return Err(ToolError::InvalidInput("input cannot be empty".to_owned()));
//!     }
//!     Ok(())
//! }
//!
//! let report = validate_input("").into_diagnostic_result().unwrap_err();
//! assert!(format!("{report:?}").contains("input cannot be empty"));
//! ```
#![deny(missing_docs)]
// langchainx — thin re-export facade over extracted crates.
// All original source code lives in crates/langchainx-*.
// Each module below is a single-line glob re-export delegating to the
// corresponding langchainx-* crate.

#[cfg(feature = "test-utils")]
pub mod test_utils;

pub mod agent;
pub mod chain;
pub mod diagnostics;
pub mod document_loaders;
pub mod embedding;
pub mod language_models;
pub mod llm;
pub mod memory;
pub mod output_parsers;
pub mod prompt;
pub mod schemas;
pub mod semantic_router;
pub mod text_splitter;
pub mod tools;
pub mod vectorstore;

pub use langchainx_chain::sequential_chain;
pub use langchainx_core::LangChainError;
pub use langchainx_macros::{chain, llm, prompt, tool};
pub use langchainx_prompt::{
    fmt_message, fmt_placeholder, fmt_template, message_formatter, prompt_args, template_fstring,
    template_jinja2,
};
pub use langchainx_vectorstore::{add_documents, similarity_search};
pub use url;

#[cfg(feature = "ollama")]
pub use langchainx_llm::ollama;
