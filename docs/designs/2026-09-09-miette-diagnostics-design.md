# Design: Workspace-Wide Miette Diagnostics

## Goal

Give every langchainx-defined error a stable, actionable `miette::Diagnostic` contract while preserving existing subsystem `Result` signatures and rendering reports only at application boundaries.

## Approved Approach

Use a dedicated central-contract crate named `langchainx-diagnostics`, with always-available diagnostic metadata in libraries and rich terminal rendering enabled only by binaries.

## Approved Constraints

- Every project-defined error type implements `miette::Diagnostic`.
- Existing public error enums, variants, and subsystem `Result<T, ExistingError>` signatures remain unchanged.
- `LangChainError` may narrow its boxed payload from `dyn Error` to `dyn Diagnostic` so nested diagnostic metadata survives facade aggregation.
- Diagnostic source text may include prompts, model output, SQL, and document excerpts after centralized sanitization.
- Credentials, headers, cookies, connection strings, URL secrets, and complete HTTP request or response dumps are never attached.
- Diagnostic codes are stable public identifiers after release.

## Context Map

### Files to Add

| File | Purpose |
| --- | --- |
| `crates/langchainx-diagnostics/Cargo.toml` | Foundational crate manifest with the lightweight Miette dependency |
| `crates/langchainx-diagnostics/src/lib.rs` | Public diagnostic contract and Miette re-exports |
| `crates/langchainx-diagnostics/src/source.rs` | Central source sanitization port and default implementation |
| `crates/langchainx-diagnostics/tests/contract.rs` | Contract, boxing, conversion, sanitization, and size-bound tests |
| `src/diagnostics.rs` | Facade re-export for diagnostic APIs |
| `crates/langchainx-testsuite/src/contracts/diagnostic.rs` | Reusable assertions for diagnostic codes and metadata |
| `tests/conformance_diagnostic.rs` | Cross-crate diagnostic conformance coverage |

### Workspace And Manifest Files to Modify

| File | Relationship |
| --- | --- |
| `Cargo.toml` | Add the workspace member, shared Miette version, and facade dependency |
| `Cargo.lock` | Resolve the direct Miette 7.6 dependency alongside SurrealDB's transitive Miette 5.10 |
| `src/lib.rs` | Export the new `diagnostics` facade module |
| `crates/langchainx-core/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-llm/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-prompt/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-output-parsers/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-embedding/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-chain/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-text-splitter/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-semantic-router/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-tools/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-loaders/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-vectorstore/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-agent/Cargo.toml` | Depend on `langchainx-diagnostics` |
| `crates/langchainx-testsuite/Cargo.toml` | Depend on `langchainx-diagnostics` for conformance assertions |
| `xtask/Cargo.toml` | Replace `anyhow` with diagnostics plus Miette's `fancy-no-backtrace` feature |

`langchainx-memory` and `langchainx-macros` define no independent error types and therefore require no direct diagnostics dependency.

### Error Definitions To Modify

| File | Error types |
| --- | --- |
| `crates/langchainx-core/src/error.rs` | `LangChainError` |
| `crates/langchainx-core/src/tools.rs` | `ToolError` |
| `crates/langchainx-llm/src/language_models/error.rs` | `LLMError` |
| `crates/langchainx-llm/src/claude/error.rs` | `AnthropicError` |
| `crates/langchainx-llm/src/deepseek/error.rs` | `DeepseekError` |
| `crates/langchainx-llm/src/qwen/error.rs` | `QwenError` |
| `crates/langchainx-prompt/src/prompt/error.rs` | `PromptError` |
| `crates/langchainx-output-parsers/src/error.rs` | `OutputParserError` |
| `crates/langchainx-embedding/src/embedding/error.rs` | `EmbedderError` |
| `crates/langchainx-chain/src/error.rs` | `ChainError` |
| `crates/langchainx-text-splitter/src/error.rs` | `TextSplitterError` |
| `crates/langchainx-semantic-router/src/index/error.rs` | `IndexError` |
| `crates/langchainx-semantic-router/src/route_layer/error.rs` | `RouterBuilderError`, `RouteLayerBuilderError`, `RouteLayerError` |
| `crates/langchainx-tools/src/toolkits/common.rs` | Private `ToolNameError`, which currently lacks `Error` |
| `crates/langchainx-tools/src/toolkits/mcp/error.rs` | `McpClientError`, `McpToolkitError` |
| `crates/langchainx-tools/src/toolkits/openapi/error.rs` | `OpenApiToolkitError` |
| `crates/langchainx-loaders/src/error.rs` | `LoaderError` |
| `crates/langchainx-loaders/src/markdown_serializer.rs` | `MarkdownSerializerError` |
| `crates/langchainx-vectorstore/src/error.rs` | `VectorStoreError` |
| `crates/langchainx-agent/src/error.rs` | `AgentError` |

### Sensitive Error Construction Paths To Modify

| File | Risk and required change |
| --- | --- |
| `crates/langchainx-loaders/src/google_drive_loader/mod.rs` | Do not retain complete Google API response bodies in displayable diagnostics |
| `crates/langchainx-tools/src/serpapi/serpapi.rs` | Strip the credential-bearing query string before retaining request failures |
| `crates/langchainx-tools/src/wolfram/wolfram.rs` | Strip the `appid` query parameter before retaining request failures |
| `crates/langchainx-vectorstore/src/pgvector/builder.rs` | Do not retain credential-bearing connection URLs in connection diagnostics |
| `crates/langchainx-vectorstore/src/error.rs` | Replace unrestricted foreign backend strings with sanitized messages before diagnostic attachment |
| `crates/langchainx-llm/src/qwen/response.rs` | Sanitize untrusted provider messages before diagnostic attachment |
| `crates/langchainx-llm/src/claude/client.rs` | Sanitize untrusted provider messages before diagnostic attachment |
| `crates/langchainx-agent/src/executor.rs` | Preserve typed errors for reporting and avoid adding new raw diagnostic logging |

The redacted `Debug` implementation in `crates/langchainx-tools/src/toolkits/openapi/transport.rs` and opaque transport mapping in `crates/langchainx-tools/src/toolkits/openapi/reqwest_transport.rs` are the reference patterns.

### Application Boundary Files To Modify

| File | Change |
| --- | --- |
| `xtask/src/main.rs` | Return `miette::Result` and install the rich report handler |
| `xtask/src/bump.rs` | Convert external errors with `IntoDiagnostic` and attach operation context |
| `xtask/src/checkpoint.rs` | Convert I/O and Serde failures without erasing diagnostic context |
| `xtask/src/session.rs` | Replace `anyhow::Context` and option conversion with Miette equivalents |
| `xtask/src/gates/mod.rs` | Use Miette result types for composed gates |
| `xtask/src/gates/gate.rs` | Use Miette result types for gate execution |
| `xtask/src/gates/fmt.rs` | Convert xshell failures and retain gate context |
| `xtask/src/gates/clippy.rs` | Convert xshell failures and retain gate context |
| `xtask/src/gates/audit.rs` | Convert xshell failures and retain gate context |
| `xtask/src/gates/build.rs` | Convert xshell failures and retain gate context |
| `xtask/src/gates/test.rs` | Convert xshell failures and retain gate context |

Examples that currently return `Box<dyn Error>` may adopt report rendering later without changing library behavior; they are not required for the first migration.

### Existing Type-Erased Boundaries

The workspace still contains public and internal `Box<dyn Error>` signatures in retrievers, SQL tools, speech storage, vector-store builders, and selected integrations. Preserving those signatures means diagnostic metadata can be generic at those boundaries. Replacing them is a separate API migration and this design does not claim lossless propagation through them.

### Test Coverage

| Location | Coverage |
| --- | --- |
| `crates/langchainx-diagnostics/tests/contract.rs` | Marker bounds, boxed diagnostic conversion, report conversion, sanitization, UTF-8 truncation, URL stripping, and maximum source size |
| `crates/langchainx-testsuite/src/contracts/diagnostic.rs` | Reusable code-prefix, help, severity, and diagnostic-source assertions |
| `tests/conformance_diagnostic.rs` | Representative constructible variants from every error-owning crate |
| `xtask/tests/cli.rs` | Existing CLI behavior plus deterministic rich error rendering |

No Miette snapshots exist today. New snapshots use synthetic sanitized fixtures only and never live provider data.

### Risk

- `LangChainError` boxed fields become `BoxDiagnostic`; direct downstream enum construction may require adjustment while existing typed `From` conversions remain available.
- Miette 7.6 and SurrealDB's transitive Miette 5.10 coexist as distinct trait versions; diagnostics from the older transitive version are treated as foreign errors.
- Deriving `Diagnostic` generates references to `miette::Diagnostic`; each error module must import the diagnostics crate's `miette` re-export or depend on Miette directly.
- Existing type-erased boundaries remain lossy by explicit scope decision.
- Source attachment increases accidental disclosure risk and therefore must be impossible without the central sanitizer.
- The worktree already contains unrelated edits and an in-progress unsupported-stream test; implementation must preserve and isolate those changes.

## Crate Ownership

- **Owner crate**: `langchainx-diagnostics` owns diagnostic contracts, source sanitization, lightweight Miette re-exports, and report conversion.
- **Error-owning crates**: retain ownership of their error enums, codes, variant-specific help, and source-chain decisions.
- **Facade**: `langchainx` re-exports diagnostics without owning policy.
- **Application adapter**: `xtask` owns rich terminal handler installation and rendering.

`langchainx-diagnostics` depends only on Miette and has no dependency on another workspace crate. This keeps it below `langchainx-core` and prevents dependency cycles.

## Dependencies And Features

The workspace pins Miette 7.6.0.

```toml
miette = { version = "7.6.0", default-features = false, features = ["derive"] }
```

`langchainx-diagnostics` exposes a `fancy-no-backtrace` feature that forwards to `miette/fancy-no-backtrace`. Library crates use default lightweight features; `xtask` enables rich rendering.

## Public API

### Re-exports

```rust
pub use miette;
pub use miette::{Diagnostic, NamedSource, Report, Severity, SourceCode, SourceSpan};
```

### Traits

```rust
pub trait LangChainDiagnostic:
    std::error::Error + Diagnostic + Send + Sync + 'static
{
}

pub trait DiagnosticResultExt<T> {
    fn into_diagnostic_result(self) -> miette::Result<T>;
}

pub trait DiagnosticSourceSanitizer: Send + Sync {
    fn sanitize(
        &self,
        kind: DiagnosticSourceKind,
        name: &str,
        source: &str,
    ) -> SanitizedDiagnosticSource;
}
```

`LangChainDiagnostic` has a blanket implementation for every type satisfying its supertraits. `DiagnosticResultExt<T>` is implemented for `Result<T, E>` where `E: LangChainDiagnostic` and converts failures with `miette::Report::new`.

### Types

```rust
pub type BoxDiagnostic = Box<dyn Diagnostic + Send + Sync + 'static>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DiagnosticSourceKind {
    Prompt,
    ModelOutput,
    Sql,
    Document,
    Configuration,
    Url,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosticSourceLimits {
    max_bytes: usize,
    max_lines: usize,
}

#[derive(Clone, Debug)]
pub struct SanitizedDiagnosticSource {
    source: NamedSource<String>,
    truncated: bool,
}

#[derive(Clone, Debug)]
pub struct DefaultDiagnosticSourceSanitizer {
    limits: DiagnosticSourceLimits,
}
```

### Functions And Methods

```rust
impl DiagnosticSourceLimits {
    pub const fn new(max_bytes: usize, max_lines: usize) -> Self;
    pub const fn max_bytes(self) -> usize;
    pub const fn max_lines(self) -> usize;
}

impl Default for DiagnosticSourceLimits;

impl SanitizedDiagnosticSource {
    pub fn source(&self) -> &NamedSource<String>;
    pub fn into_source(self) -> NamedSource<String>;
    pub const fn is_truncated(&self) -> bool;
}

impl DefaultDiagnosticSourceSanitizer {
    pub const fn new(limits: DiagnosticSourceLimits) -> Self;
}

impl Default for DefaultDiagnosticSourceSanitizer;
```

Default source limits are 8 KiB and 100 lines. Sanitization normalizes line endings, removes ANSI and non-printing control characters, strips URL user information/query/fragment data, redacts credential-like assignments with deterministic replacement tokens, and truncates only on UTF-8 boundaries.

## Error Diagnostic Contract

Every project-defined error implements `Diagnostic` and follows these rules:

1. Every non-transparent variant has a stable code in `langchainx::<component>::<condition>` form.
2. `Severity::Error` is implicit unless a future non-error diagnostic type explicitly requires another severity.
3. Actionable caller/configuration failures provide help text; transient provider failures identify retryability without promising a retry policy.
4. Wrappers around langchainx diagnostics forward diagnostic metadata.
5. Wrappers around foreign errors retain their Rust `Error::source` chain but expose a langchainx-owned code and sanitized help.
6. Raw `NamedSource::new`, `#[source_code]`, and report `with_source_code` calls are forbidden outside `langchainx-diagnostics`; application code attaches only `SanitizedDiagnosticSource::into_source()`.
7. Existing error strings remain display-compatible unless they currently expose credentials or complete remote payloads, in which case they become opaque and sanitized.

`LangChainError` manually delegates `Diagnostic` methods to its boxed inner diagnostic so codes, help, source labels, related diagnostics, and diagnostic sources survive aggregation.

## Data Flow

1. A subsystem validates input or receives a foreign failure.
2. The owning crate converts it into its existing typed error enum with a stable diagnostic code and safe help.
3. If source text is useful, the application passes it through `DiagnosticSourceSanitizer` before report attachment.
4. Optional facade aggregation boxes the typed diagnostic as `BoxDiagnostic` inside `LangChainError` without discarding metadata.
5. A binary converts the final typed error through `DiagnosticResultExt` and renders the resulting Miette report.

## Hexagonal Boundaries

- **Diagnostic protocol port**: `LangChainDiagnostic` in `langchainx-diagnostics`.
- **Source-sanitization port**: `DiagnosticSourceSanitizer` in `langchainx-diagnostics`.
- **Default sanitization adapter**: `DefaultDiagnosticSourceSanitizer` in `langchainx-diagnostics`.
- **Terminal rendering adapter**: Miette's fancy handler configured by `xtask`; no library installs a global hook.
- **Foreign-error adapters**: existing subsystem error variants continue to translate provider, transport, storage, and parser failures.

## Migration Order

1. Add `langchainx-diagnostics`, its source-policy tests, and workspace wiring.
2. Migrate `langchainx-core`, including `ToolError` and `LangChainError` delegation.
3. Migrate leaf component errors: prompt, output parsers, text splitter, LLM providers, embedding, and loaders.
4. Migrate composed component errors: vector store, chain, semantic router, tools, and agent.
5. Add testsuite contracts and facade conformance coverage.
6. Migrate `xtask` from Anyhow to Miette and enable rich rendering.
7. Run a source-attachment audit and documentation pass.

Each migration step must compile and pass its affected crate tests before the next dependency layer begins.

## Out Of Scope

- Implementing `Diagnostic` for third-party error types.
- Changing existing type-erased `Box<dyn Error>` APIs other than `LangChainError`.
- Redesigning existing public error enum variants or subsystem result signatures.
- Replacing logging/tracing events with diagnostics.
- Eliminating unrelated panics or converting non-error telemetry.
- Adding a custom derive macro, localization, HTTP problem-details output, or a JSON diagnostic protocol.
- Migrating every example in the first implementation wave.

## Verification Strategy

- Compile-time assertions require every project-defined error to satisfy `LangChainDiagnostic`.
- Runtime conformance verifies non-empty `langchainx::` codes and representative help/source behavior.
- Sanitizer property tests inject secrets into every supported source kind and assert they never survive output.
- UTF-8 and line-bound property tests verify truncation cannot create invalid spans or exceed limits.
- Snapshot tests cover deterministic sanitized reports only.
- Dependency checks confirm no workspace crate cycle and record the intentional Miette 5/7 duplication.

## Design Risks

- **Compatibility**: direct construction of `LangChainError` variants with `Box<dyn Error>` may break; existing typed conversions remain the supported path.
- **Disclosure**: source-rich diagnostics can leak sensitive data if code bypasses sanitization; CI must enforce the approved construction boundary.
- **Trait-version split**: transitive Miette 5 diagnostics are foreign to the workspace's Miette 7 contract.
- **Scope size**: the migration crosses many crates and must be planned as serialized dependency waves rather than one atomic edit.
- **Metadata gaps**: preserving current variants means some errors can initially provide only code/help, not labeled source spans.
