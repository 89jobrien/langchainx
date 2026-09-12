//! Built-in agent tools for search, databases, files, commands, containers, and analysis.
#![deny(missing_docs)]
pub use langchainx_core::tools::{Tool, ToolError};

pub(crate) fn sanitize_request_error(error: reqwest::Error) -> String {
    error.without_url().to_string()
}

pub mod wolfram;
pub use wolfram::Wolfram;

pub mod scraper;
pub use scraper::WebScrapper;

pub mod sql;
pub use sql::{Dialect, Engine, SQLDatabase, SQLDatabaseBuilder};

pub mod duckduckgo;
pub use duckduckgo::{DuckDuckGoSearchResults, SearchResult};

pub mod serpapi;
pub use serpapi::SerpApi;

pub mod command_executor;
pub use command_executor::CommandExecutor;

pub mod text2speech;
pub use text2speech::{SpeechStorage, Text2SpeechOpenAI};

// Placeholder modules — not yet implemented. Tracking: issue #39.
// Hidden from public docs until implementation is complete.
#[doc(hidden)]
pub mod confluence;
#[doc(hidden)]
pub mod google;
#[doc(hidden)]
pub mod jira;

pub mod container;
pub use container::{ContainerRuntime, ContainerTool};

pub mod minibox;
pub use minibox::MiniboxTool;

pub mod shell;

#[cfg(any(feature = "openapi-toolkit", feature = "mcp-toolkit", test))]
pub mod toolkits;

pub mod cargo;
pub use cargo::{CargoTestTool, ClippyTool};

pub mod kani;
pub use kani::KaniTool;

pub mod rustqual;
pub use rustqual::RustqualTool;

pub mod agentlint;
pub use agentlint::AgentlintTool;

#[cfg(test)]
mod tests {
    #[test]
    fn search_errors_omit_url_credentials() {
        let secret = "search-secret-value";
        let error = reqwest::Client::new()
            .get(format!("http://[::1]:invalid/search?api_key={secret}"))
            .build()
            .expect_err("invalid port must fail request construction");

        let message = super::sanitize_request_error(error);

        assert!(!message.contains(secret));
        assert!(!message.contains("api_key"));
        assert!(!message.contains("appid"));
    }
}
