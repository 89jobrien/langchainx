# Design: Workspace Hardening Program

## Goal

Resolve every confirmed workspace review finding through dependency-ordered, test-driven changes
that make autonomous tool execution safe, public APIs predictable, CI authoritative, releases
publishable, and resource use bounded.

## Approved Approach

Use a dependency-ordered TDD program: security foundations first, then correctness, delivery
integrity, API quality, and finally performance and documentation ratchets.

## Contents

1. [Bounded tool process execution](#unit-1-bounded-tool-process-execution)
2. [Loader process isolation](#unit-2-loader-process-isolation)
3. [Read-only SQL boundary](#unit-3-read-only-sql-boundary)
4. [Agent authorization and budgets](#unit-4-agent-authorization-and-budgets)
5. [Vector-store safety](#unit-5-vector-store-safety)
6. [Chain and memory semantics](#unit-6-chain-and-memory-semantics)
7. [LLM provider bounds](#unit-7-llm-provider-bounds)
8. [Embedding adapter bounds](#unit-8-embedding-adapter-bounds)
9. [Loader containment and streaming](#unit-9-loader-containment-and-streaming)
10. [Delivery integrity program](#program-10-delivery-integrity)
11. [Public API and documentation ratchet](#program-11-public-api-and-documentation-ratchet)
12. [Finding traceability](#finding-traceability)
13. [Shared data flow](#shared-data-flow)
14. [Compatibility and risk](#compatibility-and-risk)
15. [Out of scope](#out-of-scope)

## Release Strategy

The hardening program targets `0.5.0`. Existing misspelled APIs remain as deprecated aliases until
`0.6.0` or later. Public-field privatization, typed trait errors, safe defaults, and exhaustive
error-enum changes are intentional pre-1.0 breaking changes.

No new workspace crate is required. Each design unit affects no more than three production crates.

## Unit 1: Bounded Tool Process Execution

### Crate Ownership

- Owner: `langchainx-tools`
- Affected adapters: Bash, Nu, command executor, container, Minibox, Cargo, Clippy, Kani,
  rustqual, and agentlint
- Existing MCP stdio lifecycle remains separate but satisfies the same process conformance tests

### Public API

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessLimits {
    timeout: std::time::Duration,
    output_bytes: usize,
}

impl ProcessLimits {
    pub fn new(
        timeout: std::time::Duration,
        output_bytes: usize,
    ) -> Result<Self, ToolError>;

    pub fn timeout(&self) -> std::time::Duration;
    pub fn output_bytes(&self) -> usize;
    pub fn conservative() -> Self;
}

pub trait ProcessLimited: Sized {
    fn with_process_limits(self, limits: ProcessLimits) -> Self;
}
```

`ProcessLimits::conservative()` returns a 60-second timeout and 64 KiB output limit. Construction
rejects timeouts above 15 minutes and output limits above 1 MiB.

The subprocess runner remains crate-private. Every process adapter uses
`tokio::process::Command`, bounded concurrent stdout/stderr drains, a hard deadline,
`kill_on_drop(true)`, process-group termination where supported, and explicit reaping.
Every listed public adapter implements `ProcessLimited`. MCP retains its richer existing limit
configuration and is checked through the shared process-lifecycle conformance contract.

### Data Flow

Tool input -> validated `ProcessLimits` -> isolated child process -> bounded capture -> typed
`ToolError` or structured output.

### Tests

- Reject zero and excessive limits.
- Cap combined output without deadlocking either pipe.
- Kill descendants and reap the child on timeout.
- Verify every listed tool adapter delegates to the bounded runner.

## Unit 2: Loader Process Isolation

### Crate Ownership

- Owner: `langchainx-loaders`
- Affected adapters: Pandoc and Git commit loaders

No new public API is required. Pandoc subprocesses use an internal bounded async process helper.
Synchronous `gix` traversal runs in `spawn_blocking` and sends through an async bounded channel.

### Tests

- A timed-out Pandoc child is killed and reaped.
- Pandoc output is bounded.
- Git traversal cannot deadlock a current-thread Tokio runtime.
- Backpressure does not block an async executor worker.

## Unit 3: Read-Only SQL Boundary

### Crate Ownership

- Port and PostgreSQL adapter: `langchainx-tools`
- LLM-generated query consumer: `langchainx-chain`

### Public API

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlQueryLimits {
    timeout: std::time::Duration,
    max_rows: usize,
    max_output_bytes: usize,
}

impl SqlQueryLimits {
    pub fn new(
        timeout: std::time::Duration,
        max_rows: usize,
        max_output_bytes: usize,
    ) -> Result<Self, SqlError>;

    pub fn timeout(&self) -> std::time::Duration;
    pub fn max_rows(&self) -> usize;
    pub fn max_output_bytes(&self) -> usize;
    pub fn conservative() -> Self;
}

#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum SqlError {
    #[error("invalid SQL limit: {field}")]
    InvalidLimit { field: &'static str },
    #[error("SQL parse failed: {message}")]
    Parse { message: String },
    #[error("SQL query denied: {reason}")]
    Denied { reason: String },
    #[error("table is not visible: {table}")]
    UnknownTable { table: String },
    #[error("SQL query timed out")]
    Timeout,
    #[error("SQL {kind} limit exceeded: {limit}")]
    ResultLimit { kind: &'static str, limit: usize },
    #[error("database operation failed: {message}")]
    Database { message: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SqlQueryContext<'a> {
    pub dialect: Dialect,
    pub sql: &'a str,
}

pub trait SqlQueryPolicy: Send + Sync {
    fn authorize(&self, query: &SqlQueryContext<'_>) -> Result<SqlPolicyDecision, SqlError>;
}

#[derive(Debug, Default)]
pub struct ReadOnlySqlPolicy;

#[derive(Debug, Default)]
pub struct AllowAllSqlPolicy;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlPolicyDecision {
    Allow,
    Deny { reason: String },
}

pub struct AuthorizedSql<'a> {
    sql: &'a str,
}

impl AuthorizedSql<'_> {
    pub fn as_str(&self) -> &str;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlQueryResult {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    truncated: bool,
}

impl SqlQueryResult {
    pub fn new(
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
        truncated: bool,
    ) -> Result<Self, SqlError>;

    pub fn columns(&self) -> &[String];
    pub fn rows(&self) -> &[Vec<String>];
    pub fn truncated(&self) -> bool;
}

#[async_trait::async_trait]
pub trait Engine: Send + Sync {
    fn dialect(&self) -> Dialect;

    async fn query(
        &self,
        query: &AuthorizedSql<'_>,
        limits: &SqlQueryLimits,
    ) -> Result<SqlQueryResult, SqlError>;

    async fn table_names(&self) -> Result<Vec<String>, SqlError>;
    async fn table_info(&self, table: &str) -> Result<String, SqlError>;
    async fn close(&self) -> Result<(), SqlError>;
}

impl SQLDatabaseBuilder {
    pub fn query_policy(self, policy: std::sync::Arc<dyn SqlQueryPolicy>) -> Self;
    pub fn query_limits(self, limits: SqlQueryLimits) -> Self;
}
```

The existing `Dialect` enum gains `Debug`, `Clone`, `Copy`, `PartialEq`, and `Eq`. The private
field on `AuthorizedSql` ensures only `SQLDatabase`, after an `Allow` decision, can construct an
executable query. External policy implementations return decisions, not authorization tokens.
`SqlQueryLimits::conservative()` uses 30 seconds, 100 rows, and 1 MiB; construction rejects values
above 5 minutes, 10,000 rows, or 16 MiB.

`ReadOnlySqlPolicy` is the default. It accepts exactly one parsed query statement and rejects
DDL, DML, transactions, session statements, `SELECT INTO`, mutating CTEs, comments that conceal
additional statements, and unknown syntax. The PostgreSQL adapter executes in a read-only
transaction with statement timeout and streams at most the configured rows and bytes.

### Hexagonal Boundary

- Port: `SqlQueryPolicy` and `Engine` in `langchainx-tools::sql`
- Adapter: `PostgreSQLEngine`
- Consumer: `SQLDatabaseChain`

### Tests

- Accept a single read-only query.
- Reject mutation, multiple statements, mutating CTEs, and unrecognized syntax.
- Prove rejected model output never reaches the fake engine.
- Enforce row, byte, and time limits.
- Reject requested tables outside the visible-table set.

## Unit 4: Agent Authorization And Budgets

### Crate Ownership

- Policy and executor: `langchainx-agent`
- Shared tool error variants: `langchainx-core`
- Cycle-free chain boundary: `langchainx-chain`

### Public API

```rust
#[derive(Debug, Clone, Copy)]
pub struct ToolCallContext<'a> {
    pub tool_name: &'a str,
    pub input: &'a serde_json::Value,
    pub plan_index: usize,
    pub global_tool_call_index: usize,
}

#[async_trait::async_trait]
pub trait ToolExecutionPolicy: Send + Sync {
    async fn authorize(&self, context: &ToolCallContext<'_>) -> Result<(), ToolError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolExecutionBudget {
    max_calls: usize,
    max_calls_per_tool: usize,
    max_input_bytes: usize,
    max_output_bytes: usize,
    max_total_output_bytes: usize,
}

impl ToolExecutionBudget {
    pub fn new(
        max_calls: usize,
        max_calls_per_tool: usize,
        max_input_bytes: usize,
        max_output_bytes: usize,
        max_total_output_bytes: usize,
    ) -> Result<Self, ToolError>;

    pub fn max_calls(&self) -> usize;
    pub fn max_calls_per_tool(&self) -> usize;
    pub fn max_input_bytes(&self) -> usize;
    pub fn max_output_bytes(&self) -> usize;
    pub fn max_total_output_bytes(&self) -> usize;
    pub fn conservative() -> Self;
}

#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum AgentExecutionError {
    #[error(transparent)]
    Agent(#[from] AgentError),
    #[error(transparent)]
    Tool(#[from] ToolError),
    #[error("tool execution budget exceeded: {limit}")]
    BudgetExceeded { limit: &'static str },
}

impl<A: Agent> AgentExecutor<A> {
    pub fn with_tool_policy(self, policy: std::sync::Arc<dyn ToolExecutionPolicy>) -> Self;
    pub fn with_tool_budget(self, budget: ToolExecutionBudget) -> Self;
    pub async fn execute_agent(
        &self,
        input_variables: PromptArgs,
    ) -> Result<GenerateResult, AgentExecutionError>;
}
```

`ToolExecutionBudget::conservative()` returns 10 total calls, 5 calls per tool, 64 KiB per input,
1 MiB per output, and 4 MiB total output. Construction rejects more than 1,000 calls, 10 MiB per
input, 16 MiB per output, or 64 MiB total output.

Authorization and budget reservation occur immediately before every tool call, including each
action in a model-produced batch. Failed calls consume budget. Defaults are finite. The legacy
signed iteration setter validates and converts without a lossy cast, then becomes deprecated in
favor of the budget API.
`execute_agent()` preserves agent and tool sources. The `Chain` implementation maps that error to
the dependency-neutral `ChainError::ExternalDiagnostic`; `langchainx-chain` never depends on
`langchainx-agent`, so no cycle is introduced.
The existing `ChainError` enum gains exactly one dependency-neutral variant:
`ExternalDiagnostic(langchainx_diagnostics::BoxDiagnostic)`.
Tool, prompt, action, observation, and SQL logs record only names, indexes, sizes, status, and
diagnostic codes. They never record raw commands, prompts, model output, SQL, tool input, or tool
output. Unit 1 applies this rule to process tools and Unit 3 applies it to SQL execution.

### Tests

- Deny before invoking the tool.
- Enforce per-tool and aggregate budgets inside one action batch.
- Reject oversized inputs and outputs.
- Reject negative legacy limits.
- Preserve typed policy, budget, planning, and tool failures.

## Unit 5: Vector-Store Safety

### Crate Ownership

- Owner: `langchainx-vectorstore`
- Existing ports consumed from `langchainx-core` and `langchainx-embedding`

### Public API

No new public SurrealDB identifier type is required. Existing builder methods remain, but
`build()` validates every identifier using the same restricted ASCII grammar as pgvector and
SQLite adapters. All builders return `VectorStoreError` instead of `Box<dyn Error>`.

```rust
impl<T> VecStoreOptions<T> {
    pub fn with_insertion_batch_size(self, size: std::num::NonZeroUsize) -> Self;
    pub fn with_namespace(self, namespace: impl Into<String>) -> Self;
}
```

The legacy `with_name_space` and `new_with_compatiblity` methods become deprecated forwarding
aliases. Backend response decoders use checked access and preserve sanitized source errors.

### Tests

- Reject unsafe SurrealDB collection and table identifiers before I/O.
- Return typed errors for missing IDs and malformed OpenSearch/Qdrant responses.
- Preserve document and ID order across bounded insertion batches.
- Stop later batches after a cardinality or dimension mismatch.

## Unit 6: Chain And Memory Semantics

### Crate Ownership

- Chain behavior: `langchainx-chain`
- LLM call-scoped options: `langchainx-llm`
- Bounded memory: `langchainx-memory`

### Public API

```rust
#[async_trait::async_trait]
pub trait LLM: Sync + Send {
    async fn generate(&self, messages: &[Message]) -> Result<GenerateResult, LLMError>;

    async fn generate_with_options(
        &self,
        messages: &[Message],
        options: Option<&CallOptions>,
    ) -> Result<GenerateResult, LLMError> {
        let _ = options;
        self.generate(messages).await
    }
}

impl WindowBufferMemory {
    pub fn with_max_bytes(self, max_bytes: std::num::NonZeroUsize) -> Self;
}
```

`generate_with_options` has a default implementation that delegates to the retained `generate`
method when options are absent or unsupported. `LLMChain` retains call-scoped options and
never mutates a shared LLM. `invoke()` delegates to `call()`. `SequentialChain` computes external
inputs in execution order and reports the same set from `required_keys()` and `get_input_keys()`.
Zero-capacity window memory is a safe no-op, and chain defaults use bounded memory. Byte usage is
the sum of UTF-8 content bytes plus serialized tool-call bytes. Eviction removes oldest messages
until both count and byte limits hold; an individually oversized message is not retained.

### Tests

- Prove `call()` and `invoke()` apply the same non-identity parser.
- Prove sequential external keys account only for earlier outputs.
- Prove shared LLM options are applied without `Arc` uniqueness.
- Prove zero-capacity memory never panics.
- Prove default conversational memory evicts by count and byte budget.

## Unit 7: LLM Provider Bounds

### Crate Ownership

- Owner: `langchainx-llm`

### Public API

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlmHttpLimits {
    response_body_bytes: usize,
    sse_frame_bytes: usize,
    timeout: std::time::Duration,
}

impl LlmHttpLimits {
    pub fn new(
        response_body_bytes: usize,
        sse_frame_bytes: usize,
        timeout: std::time::Duration,
    ) -> Result<Self, LLMError>;

    pub fn response_body_bytes(&self) -> usize;
    pub fn sse_frame_bytes(&self) -> usize;
    pub fn timeout(&self) -> std::time::Duration;
    pub fn conservative() -> Self;
}

impl Claude {
    pub fn with_http_limits(self, limits: LlmHttpLimits) -> Self;
}

impl Deepseek {
    pub fn with_http_limits(self, limits: LlmHttpLimits) -> Self;
}

impl Qwen {
    pub fn with_http_limits(self, limits: LlmHttpLimits) -> Self;
}

impl<C: Config> OpenAI<C> {
    pub fn with_http_limits(self, limits: LlmHttpLimits) -> Self;
}

impl Ollama {
    pub fn with_http_limits(self, limits: LlmHttpLimits) -> Self;
}
```

Provider structs retain reusable clients. JSON bodies, SSE frames, and complete operations are
bounded. Empty or malformed successful responses become typed errors. A crate-private injectable
transport permits deterministic body-limit and deadline tests without exposing `reqwest` types.
`LlmHttpLimits::conservative()` uses an 8 MiB body, 1 MiB SSE frame, and 2-minute deadline;
construction rejects more than 64 MiB, 8 MiB, or 10 minutes respectively.

### Tests

- Reject empty choices, missing content, and oversized SSE frames.
- Enforce complete-operation deadlines.
- Verify redacted `Debug` never exposes provider credentials.

## Unit 8: Embedding Adapter Bounds

### Crate Ownership

- Owner: `langchainx-embedding`

### Public API

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddingHttpLimits {
    response_body_bytes: usize,
    timeout: std::time::Duration,
}

impl EmbeddingHttpLimits {
    pub fn new(
        response_body_bytes: usize,
        timeout: std::time::Duration,
    ) -> Result<Self, EmbedderError>;

    pub fn response_body_bytes(&self) -> usize;
    pub fn timeout(&self) -> std::time::Duration;
    pub fn conservative() -> Self;
}

impl<C: Config> OpenAiEmbedder<C> {
    pub fn with_http_limits(self, limits: EmbeddingHttpLimits) -> Self;
}

impl OllamaEmbedder {
    pub fn with_http_limits(self, limits: EmbeddingHttpLimits) -> Self;
}

impl MistralAIEmbedder {
    pub fn with_http_limits(self, limits: EmbeddingHttpLimits) -> Self;
}
```

Network embedding adapters retain reusable clients and bound complete operations. All adapters
enforce nonempty query output, document cardinality, consistent nonzero dimensions, and finite
values. A crate-private `EmbeddingTransport` port replaces opaque SDK response handling for
OpenAI, Ollama, and Mistral; its built-in Reqwest adapter enforces byte and time limits before
decoding. FastEmbed inference runs through `spawn_blocking`. `EmbeddingHttpLimits::conservative()`
uses a 16 MiB body and 2-minute deadline; construction rejects more than 128 MiB or 10 minutes.

### Tests

- Reject empty query output.
- Reject non-finite, mismatched-count, and inconsistent-dimension embeddings.
- Enforce response body and complete-operation limits.
- Verify FastEmbed does not block an async worker.

## Unit 9: Loader Containment And Streaming

### Crate Ownership

- Owner: `langchainx-loaders`
- Tokenizer cache: `langchainx-text-splitter`

### Public API

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SitemapLimits {
    body_bytes: usize,
    total_body_bytes: usize,
    urls: usize,
    timeout: std::time::Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoogleDriveLimits {
    pages: usize,
    files: usize,
    body_bytes: usize,
    total_body_bytes: usize,
    timeout: std::time::Duration,
}

impl SitemapLimits {
    pub fn new(
        body_bytes: usize,
        total_body_bytes: usize,
        urls: usize,
        timeout: std::time::Duration,
    ) -> Result<Self, LoaderError>;
    pub fn conservative() -> Self;
}

impl GoogleDriveLimits {
    pub fn new(
        pages: usize,
        files: usize,
        body_bytes: usize,
        total_body_bytes: usize,
        timeout: std::time::Duration,
    ) -> Result<Self, LoaderError>;
    pub fn conservative() -> Self;
}

impl SitemapLoader {
    pub fn with_limits(self, limits: SitemapLimits) -> Self;
}

impl GoogleDriveLoader {
    pub fn with_limits(self, limits: GoogleDriveLimits) -> Self;
}

impl DirLoaderOptions {
    pub fn with_follow_symlinks(self, follow_symlinks: bool) -> Self;
}
```

Symlinks are rejected by default. Explicitly followed links must remain under the canonical root.
Blocking filesystem, parser, PDF, Git, and source-code work uses `spawn_blocking`. Sitemap and
Drive loaders emit lazily and enforce both per-response and cumulative body limits. Sitemap
requests disable redirects and connect only to the address authorized by policy, preventing DNS
rebinding. Drive pagination rejects repeated page tokens. Token and Markdown splitters cache a
shared tokenizer.
`SitemapLimits::conservative()` permits 2 MiB per response, 64 MiB cumulative, 1,000 URLs, and a
2-minute deadline; construction caps these at 16 MiB, 1 GiB, 10,000 URLs, and 10 minutes.
`GoogleDriveLimits::conservative()` permits 100 pages, 1,000 files, 16 MiB per response, 256 MiB
cumulative, and 5 minutes; construction caps these at 1,000 pages, 100,000 files, 128 MiB,
2 GiB, and 30 minutes.
The public `SitemapLoader::with_client` method is removed in `0.5.0`; a crate-private transport
injection point supports tests without allowing callers to bypass redirect and DNS policy.

### Tests

- Reject symlink escapes and cycles.
- Prove blocking work does not occupy an async worker.
- Emit early sitemap documents and enforce limits before accumulation.
- Reject DNS rebinding, repeated Drive tokens, excessive pages/files, and oversized bodies.
- Prove tokenizer resolution happens once per reusable splitter.

## Program 10: Delivery Integrity

Program 10 is divided into independently gated units; no unit owns more than three production
crates.

### Unit 10A: Advisory And Policy Floor

- Ownership: root manifest, `Cargo.lock`, and `deny.toml`.
- Update `rustls` from `0.23.40` to at least `0.23.45` and verify
  `RUSTSEC-2026-0285` is absent.
- Add reviewed license, source, and duplicate-dependency policy rather than accepting the current
  implicit deny-all license result.
- Declare and test a workspace MSRV.

### Units 10B1-10B6: Publishable Manifest Layers

- 10B1: `langchainx-diagnostics`, `langchainx-core`, `langchainx-output-parsers`.
- 10B2: `langchainx-llm`, `langchainx-memory`, `langchainx-prompt`.
- 10B3: `langchainx-embedding`, `langchainx-text-splitter`, `langchainx-loaders`.
- 10B4: `langchainx-chain`, `langchainx-agent`, `langchainx-semantic-router`.
- 10B5: `langchainx-tools`, `langchainx-vectorstore`, `langchainx-macros`.
- 10B6: `langchainx-testsuite`, the `langchainx` facade, and the SurrealDB example package.

Each layer adds matching versions to publishable path dependencies, centralizes shared package
metadata, and passes `cargo package`. The SurrealDB example becomes non-publishable. The testsuite
remains publishable because downstream adapter authors consume its conformance contracts.

### Unit 10C: Structural Versioning And Publishing

- Ownership: `xtask`, root release workflows, and root Cargo files.
- Use `toml_edit = "0.25.15"` to read and update the workspace version structurally.
- Regenerate and stage the root lockfile after a version change.
- Reject an already-existing local or remote version tag.
- Publish crates in the manifest-layer topological order.
- Do not change `xtask` publication status; it is already non-publishable.

### Unit 10D: Authoritative Workspace Gates

- Ownership: `xtask`, root integration tests, and GitHub Actions workflows.
- Run workspace-wide format, all-target Clippy, nextest, rustdoc, advisory, package, and feature
  matrix gates through one xtask entry point.
- Configure nextest process-level groups for smolvm.
- External suites are disabled unless explicitly requested; once requested, a missing prerequisite
  is a failure rather than an early successful return.

### Units 10E1-10E3: Dependency And Package Surface

- 10E1 owns the facade, loaders, and LLM manifests: move test-only `mockito`, centralize direct
  versions, narrow Tokio/Reqwest features, and restrict facade package contents.
- 10E2 owns tools, vectorstore, and chain manifests: centralize direct versions, narrow runtime
  features, and define package contents.
- 10E3 owns embedding, agent, and semantic-router manifests: centralize direct versions, narrow
  runtime features, and define package contents.
- Root policy records accepted transitive duplicates with rationale instead of disabling duplicate
  checks. Remaining leaf manifests receive the same treatment within Units 10B1-10B6.

### Tests

- Parse the real aligned workspace-version syntax.
- Bump manifest and lockfile together in a fixture workspace.
- Verify every publishable path dependency has a version.
- Verify topological publish order and reject existing tags.
- Verify xtask command construction includes workspace scope and all targets.
- Prove smolvm tests cannot overlap under nextest.
- Fail explicitly when an enabled external-test prerequisite is absent.

## Program 11: Public API And Documentation Ratchet

Program 11 applies the same acceptance rules in dependency order through bounded units:

- 11A: diagnostics, core, and testsuite.
- 11B: LLM and embedding.
- 11C: prompt, output parsers, and macros.
- 11D: chain, memory, and agent.
- 11E: tools.
- 11F: vectorstore.
- 11G: loaders and text splitter.
- 11H: semantic router, chain, and embedding.
- 11I: facade, xtask, and workspace documentation.

Every unit applies these rules where relevant:

- Every public type implements safe `Debug`; secret-bearing types use manual redaction.
- Public fallible traits return typed `Send + Sync + 'static` errors.
- Configuration fields become private after accessors and builders exist.
- Correct spellings become canonical; deprecated aliases remain until `0.6.0` or later.
- Hidden placeholder integrations become private until implemented.
- Fallible and panicking APIs document `# Errors` and `# Panics` accurately.
- Every component crate gains an offline compiling quickstart.
- Facade features forward all supported component integrations.
- Workspace lint policy denies missing docs, missing debug implementations, unsafe code, and
  warnings; focused exceptions require justification.
- Rustqual thresholds ratchet from the measured baseline and no longer exclude complete production
  subsystems.
- Representative benchmarks cover chain dispatch, splitting, embedding validation, loader
  streaming, and vector insertion batching.
- README and TESTING are corrected; CONTRIBUTING is rewritten for this repository; SECURITY and
  CHANGELOG are created; release documentation is synchronized with executable behavior.

### Tests And Gates

- Compile-time assertions for `Debug`, error traits, and corrected aliases.
- API-level construction tests prove private-field invariants.
- Doctests compile every crate quickstart.
- Feature-matrix checks cover every facade forwarding feature.
- Benchmark targets compile in CI.
- Documentation links and commands are mechanically validated.

## Finding Traceability

| Confirmed finding | Design owner | First regression test |
| --- | --- | --- |
| Unbounded or orphaned subprocesses | Units 1 and 2 | `bounded_process_reaps_after_timeout` |
| LLM-generated mutating SQL | Unit 3 | `generated_mutating_sql_is_never_executed` |
| Missing agent authorization and batch budget | Unit 4 | `executor_denies_tool_before_call` |
| Sensitive prompt, SQL, tool, and observation logs | Units 1, 3, and 4 | `executor_logs_metadata_only` |
| SurrealDB identifier injection | Unit 5 | `surrealdb_rejects_unsafe_table_identifier` |
| Malformed vector responses panic | Unit 5 | `malformed_backend_response_returns_error` |
| Chain call/invoke mismatch | Unit 6 | `invoke_applies_configured_output_parser` |
| Sequential input-key mismatch | Unit 6 | `sequential_chain_reports_external_inputs` |
| Shared LLM options discarded | Unit 6 | `shared_llm_receives_chain_options` |
| Zero-capacity memory | Unit 6 | `zero_window_size_is_safe` |
| Negative or oversized agent limits | Unit 4 | `negative_legacy_limit_is_rejected` |
| Unbounded provider bodies and SSE | Unit 7 | `sse_rejects_frame_over_limit` |
| Empty embedding responses panic | Unit 8 | `empty_query_embedding_returns_error` |
| Recreated HTTP clients | Units 7 and 8 | `provider_reuses_injected_transport` |
| Blocking embedding inference | Unit 8 | `fastembed_does_not_block_async_worker` |
| Loader symlink, SSRF, and accumulation | Units 2 and 9 | `followed_symlink_cannot_escape_root` |
| Rebuilt tokenizers | Unit 9 | `tokenizer_is_resolved_once` |
| Unbounded vector batches | Unit 5 | `vector_insert_uses_bounded_batches` |
| Unbounded default conversation memory | Unit 6 | `default_memory_has_finite_limits` |
| RustSec advisory and unusable deny policy | Unit 10A | `cargo_deny_advisories_passes` |
| Unpublishable internal dependencies | Units 10B1-10B6 | `publishable_paths_have_versions` |
| Broken version bump and publish order | Unit 10C | `bump_updates_real_workspace_manifest` |
| Package-scoped CI and nextest race | Unit 10D | `xtask_ci_is_workspace_scoped` |
| Dependency and package bloat | Unit 10E | `facade_package_excludes_internal_context` |
| Missing Debug, typed errors, and docs | Program 11 | `public_api_contracts_compile` |
| Public misspellings and placeholders | Program 11 | `corrected_aliases_preserve_compatibility` |
| Missing benchmarks and stale docs | Program 11 | `documentation_commands_are_current` |

## Shared Data Flow

1. Untrusted source: model output, tool input, network response, filesystem entry, or release input.
2. Validation: typed policy, identifier parser, bounded configuration, or canonical containment.
3. Adapter execution: authorized external I/O with time, byte, row, count, and process limits.
4. Result: typed error or validated domain value with sensitive content excluded from logs.
5. Verification: deterministic unit, property, fuzz, conformance, integration, and regression tests.

## Compatibility And Risk

- Breaking API changes: yes; target release is `0.5.0`.
- New dependencies: `sqlparser = "0.63.0"` in `langchainx-tools` and
  `toml_edit = "0.25.15"` in `xtask`; neither leaks through public APIs.
- New feature flags: external integration tests become explicit opt-in features/jobs.
- Serialization changes: none planned for public message/document DTOs.
- Security behavior changes: commands, SQL, network access, and unbounded operations may now be
  denied; this is intentional.
- Release behavior changes: a release stops unless every crate packages and every target gate
  passes.

## Out Of Scope

- Removing deprecated aliases before a subsequent breaking release.
- Guaranteeing third-party service availability.
- Replacing supported provider or vector database integrations solely to reduce dependency count.
- Optimizing code without a benchmark or resource-bound regression test.
- Unrelated backlog items for streamed agent events, schema-aware JSON parsing, persistent semantic
  indexing, and unimplemented provider integrations; they were not findings in this workspace
  review and retain their existing issue tracking.
