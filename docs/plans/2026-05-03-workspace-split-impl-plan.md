---
status: done
---

# Workspace Split Implementation Record

**Date:** 2026-05-03
**Status:** Complete

## Outcome

The root package is now a thin facade over 15 focused crates. The authoritative workspace member
list is in `Cargo.toml`, and the maintained crate descriptions are in `README.md`.

## Final Layout

- Shared schemas, traits, and errors: `crates/langchainx-core/`
- Prompting and parsing: `crates/langchainx-prompt/`, `crates/langchainx-output-parsers/`
- Models and embeddings: `crates/langchainx-llm/`, `crates/langchainx-embedding/`
- Stateful composition: `crates/langchainx-memory/`, `crates/langchainx-chain/`
- Retrieval: `crates/langchainx-text-splitter/`, `crates/langchainx-loaders/`,
  `crates/langchainx-vectorstore/`
- Agent execution and tools: `crates/langchainx-agent/`, `crates/langchainx-tools/`
- Routing and macros: `crates/langchainx-semantic-router/`, `crates/langchainx-macros/`
- Shared test contracts: `crates/langchainx-testsuite/`
- Facade: `src/lib.rs`

The abandoned proposal names `langchainx-types`, `langchainx-splitters`, and
`langchainx-router` were not used in the final workspace.

## Validation

The workspace split is covered by the standard CI pipeline:

```bash
cargo xtask ci
```

The facade re-exports runtime components. `langchainx-testsuite` remains a direct development
dependency so production users do not pull in test-only contracts and fakes.
