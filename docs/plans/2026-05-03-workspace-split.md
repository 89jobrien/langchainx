---
status: done
---

# Workspace Split: Cargo Workspace + `crates/` Migration

**Date**: 2026-05-03
**Status**: Complete

## Goal

Convert the single `langchainx` crate into a Cargo workspace with per-concern crates under
`crates/`. Motivations:

- **Compile times**: independent crates compile in parallel and unchanged, unrelated leaf crates
  can reuse cached artifacts; dependent crates still rebuild when their dependencies change.
- **Publishing granularity**: users can depend on `langchainx-core` or `langchainx-llm` without
  pulling the full dep tree.
- **Boundary enforcement**: the type system prevents cross-layer leakage (e.g. `vectorstore`
  cannot accidentally import `agent` internals).

## Crate Map

This table records the final workspace rather than intermediate names from the original proposal.

| Crate | Source | Responsibility |
|---|---|---|
| `langchainx-core` | `crates/langchainx-core/src/` | Shared schemas, traits, and errors |
| `langchainx-llm` | `crates/langchainx-llm/src/` | LLM traits and provider clients |
| `langchainx-memory` | `crates/langchainx-memory/src/` | Conversation memory implementations |
| `langchainx-output-parsers` | `crates/langchainx-output-parsers/src/` | Output parsing |
| `langchainx-prompt` | `crates/langchainx-prompt/src/` | Prompt templates and formatting macros |
| `langchainx-embedding` | `crates/langchainx-embedding/src/` | Embedding traits and backends |
| `langchainx-chain` | `crates/langchainx-chain/src/` | Chain implementations |
| `langchainx-text-splitter` | `crates/langchainx-text-splitter/src/` | Text splitting |
| `langchainx-semantic-router` | `crates/langchainx-semantic-router/src/` | Semantic routing |
| `langchainx-tools` | `crates/langchainx-tools/src/` | Agent tools and plugin toolkits |
| `langchainx-loaders` | `crates/langchainx-loaders/src/` | Document loaders |
| `langchainx-vectorstore` | `crates/langchainx-vectorstore/src/` | Vector-store backends |
| `langchainx-agent` | `crates/langchainx-agent/src/` | Agents and executor |
| `langchainx-macros` | `crates/langchainx-macros/src/` | Construction macros |
| `langchainx-testsuite` | `crates/langchainx-testsuite/src/` | Shared contracts and test doubles |
| `langchainx` | `src/` | Runtime facade re-exports |

## Dependency DAG

The workspace dependency graph is encoded by the path dependencies in the root and crate
`Cargo.toml` files. The root `langchainx` facade depends on every runtime component crate.

`langchainx-testsuite` is a workspace member but is not re-exported from the facade. Crates that
need its contracts and fakes consume it as a direct development dependency.

## Directory Layout

See the root `Cargo.toml` workspace member list and `README.md` crate table for the maintained
directory inventory.

## Feature Flags

Feature flags live in leaf crate manifests. The facade forwards selected integration features;
for example, its `postgres` feature enables both `SQLDatabaseChain` and the pgvector store.

The `test-utils` facade feature exposes chain test utilities. The full conformance harness is
consumed through the direct `langchainx-testsuite` development dependency.

## Migration Strategy

The migration was completed bottom-up: shared contracts, component crates, dependent chains and
agents, then the root facade. Current validation uses `cargo xtask ci`.

## Out of Scope

- Changing any public API signatures.
- Moving `examples/` into the workspace (they stay at root, referencing the facade crate).
- Splitting LLM backends into separate crates — feature flags are sufficient granularity there.
- Publishing individual crates to crates.io before the full migration is complete and tested.
