# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Debug build with all features
cargo build --all-features

# Run tests
cargo test --all-features

# Run the exact CI pipeline
cargo xtask ci

# Run a single test
cargo test --all-features <test_name>

# Format check (CI gate)
cargo fmt --all -- --check

# Format
cargo fmt --all

# Run a specific example
cargo run --example llm_chain --all-features
```

CI runs `cargo xtask ci`: format checking, Clippy, dependency audit, release build, and release
tests. Run the same command locally before pushing.

## Architecture

This is a Rust port of LangChain organized as component crates under `crates/`. Root modules in
`src/` are compatibility facades that re-export those crates.

**Core trait layer**:

- `LLM` lives in `crates/langchainx-llm/src/language_models/llm.rs` and provides generation,
  invocation, streaming, option registration, and message formatting.
- `Chain` lives in `crates/langchainx-chain/src/chain_trait.rs` and provides calling, invocation,
  execution, streaming, input validation, and input/output key discovery.
- `Tool` lives in `crates/langchainx-core/src/tools.rs` and provides metadata, schema, input
  parsing, calling, and typed execution through `ToolError`.

**LLM backends** (`crates/langchainx-llm/src/`): OpenAI, Claude, DeepSeek, Qwen, and optional
Ollama. Provider module layouts differ; do not assume every provider has the same files.

**Chains** (`crates/langchainx-chain/src/`): `LLMChain`, `ConversationalChain`,
`ConversationalRetrieverChain`, `SequentialChain`, `StuffDocument`, and the optional
`SQLDatabaseChain`. Construction uses the corresponding builder types.

**Memory** (`crates/langchainx-memory/src/`): `SimpleMemory`, `WindowBufferMemory`, and
`DummyMemory`. Chain and agent builders receive `Arc<tokio::sync::Mutex<dyn BaseMemory>>`, usually
constructed with `.into()`.

**Embeddings** (`crates/langchainx-embedding/src/`): OpenAI and Azure OpenAI are always available;
Ollama, FastEmbed, and MistralAI are feature-gated.

**Vector stores** (`crates/langchainx-vectorstore/src/`): Postgres, Qdrant, OpenSearch, SQLite
(sqlite-vss or sqlite-vec), and SurrealDB, each behind a feature flag.

**Document loaders** (`crates/langchainx-loaders/src/`): text, PDF, HTML, CSV, JSON, Markdown,
directories, Obsidian, Pandoc, Git commits, RSS, sitemaps, Google Drive, and source code. Loaders
implement `Loader` and return streams of `Result<Document, LoaderError>`.

**Agents** (`crates/langchainx-agent/src/`): `AgentExecutor` runs the tool-use loop.
`ConversationalAgent` uses ReAct-style text parsing; `OpenAiToolAgent` uses function calling.

**Prompt system** (`crates/langchainx-prompt/src/`): formatting and argument macros compose prompt
templates. Inputs use `PromptArgs`.

**Semantic routing** (`crates/langchainx-semantic-router/src/`): static and LLM-backed routing
based on embedding similarity.

## Local-Only Files

`.ctx/private/` is gitignored and read-only — meeting transcripts, parsed JSON, summaries, and
scratch data. Never commit or import from it.

## Feature Flags

Most integrations are opt-in. Key flags: `postgres`, `qdrant`, `surrealdb`, `opensearch`,
`sqlite-vss`, `sqlite-vec`, `ollama`, `fastembed`, `mistralai`, `git`, `lopdf`, `pdf-extract`,
`html-to-markdown`, `tree-sitter`, `rss`, `sitemap`, `openapi-toolkit`, `mcp-toolkit`, and
`plugin-toolkits`. Default features are empty — core OpenAI/Claude/DeepSeek/Qwen and OpenAI/Azure
embeddings work without flags. Google Drive is available when depending directly on
`langchainx-loaders` with its `google-drive` feature.

@OPAVS.md
