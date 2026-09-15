# Design: Typed Unsupported Stream Errors

## Goal

Return a typed error when a chain does not support streaming instead of panicking in the default `Chain::stream` implementation.

## Approved Approach

Plan and ship the runtime-safety quick win independently from the agent-routing and CI quick wins.

## Context Map

### Files to Modify

| File | Purpose | Change |
| --- | --- | --- |
| `crates/langchainx-chain/src/error.rs` | Public chain error type | Add a typed unsupported-operation variant |
| `crates/langchainx-chain/src/chain_trait.rs` | Default chain behavior | Return the typed error from `stream` |
| `crates/langchainx-testsuite/src/contracts/chain.rs` | Shared chain contracts | Add an unsupported-stream assertion |
| `tests/conformance_chain.rs` | Facade conformance coverage | Exercise the new contract |
| `.agents/skills/streaming/SKILL.md` | Local streaming guidance | Document recoverable unsupported streaming |

### Dependencies

- `crates/langchainx-chain/src/lib.rs` already re-exports `ChainError` through `error::*`.
- The facade in `src/chain/mod.rs` re-exports the chain crate and requires no new module.

### Test Coverage

- Existing chain contracts cover `call`, `invoke`, `execute`, missing inputs, and output keys, but not unsupported streaming.
- Existing streaming implementations continue to override the default method.

## Crate Ownership

- **Owner crate**: `langchainx-chain` because `Chain` and `ChainError` are defined there.
- **Affected crate**: `langchainx-testsuite` for reusable behavioral coverage.

## Public API

### Types

```rust
pub enum ChainError {
    UnsupportedOperation {
        operation: &'static str,
    },
}
```

No new trait or function is introduced.

## Data Flow

1. A caller invokes `stream` through a chain implementation that does not override it.
2. The default trait method constructs `ChainError::UnsupportedOperation { operation: "stream" }`.
3. The caller receives `Err` and can recover without panic handling.

## Hexagonal Boundaries

- No external port or adapter is introduced.
- The existing `Chain` trait remains the execution boundary.

## Out of Scope

- Adding streaming to chain implementations that currently lack it.
- Changing the stream item type or `StreamData` schema.
- Adding agent execution streaming.

## Risk

- [x] Public API change: additive `ChainError` variant; exhaustive downstream matches must add a case.
- [ ] New external dependency: no.
- [ ] Feature flag required: no.
