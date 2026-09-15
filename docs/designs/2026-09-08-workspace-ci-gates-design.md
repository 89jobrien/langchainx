# Design: Workspace CI Gates

## Goal

Make local, pull-request, and branch CI execute the same workspace-wide formatting, Clippy, and nextest gates required before commits.

## Approved Approach

Plan and ship CI parity independently, with `xtask` as the single source of truth consumed by GitHub Actions.

## Context Map

### Files to Modify

| File | Purpose | Change |
| --- | --- | --- |
| `xtask/src/gates/clippy.rs` | Clippy leaf gate | Run Clippy for the workspace with warnings denied |
| `xtask/src/gates/test.rs` | Test leaf gate | Run nextest for the workspace |
| `xtask/src/main.rs` | xtask help and dispatch | Describe the exact workspace commands |
| `.github/workflows/ci.yml` | Canonical branch and tag CI | Install nextest before invoking `cargo xtask ci` |
| `.github/workflows/pr-review.yml` | PR status workflow | Replace weaker duplicate build/test steps with `cargo xtask ci` |
| `CLAUDE.md` | Contributor commands | Document the canonical gate commands |
| `AGENTS.md` | Agent commands | Match the same canonical gates |

### Dependencies

- `xtask/src/gates/mod.rs` already composes format, Clippy, audit, build, and test gates.
- `ci.yml` already delegates to `cargo xtask ci`; only nextest installation is missing.
- `pr-review.yml` currently bypasses xtask and runs only `cargo build --all-features` and `cargo test --all-features`.

### Test Coverage

- `xtask` has command/help tests, but command execution is validated by running the gates themselves.
- No nextest configuration file exists, so default nextest behavior is retained.

## Crate Ownership

- **Owner crate**: `xtask`, which already owns quality-gate composition.
- **Integration adapter**: GitHub Actions workflows.

## Public API

No library API changes are introduced.

The canonical leaf commands are:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-features -- -D warnings
cargo nextest run --workspace --all-features
```

## Data Flow

1. A developer or workflow invokes `cargo xtask ci`.
2. `xtask` runs the workspace gates in a fixed order and stops on the first failure.
3. GitHub Actions reports the same result for pull requests and branch pushes.

## Hexagonal Boundaries

- `xtask` is the command orchestration core.
- GitHub Actions is an external CI adapter that installs prerequisites and invokes xtask.

## Out of Scope

- Benchmark, fuzzing, coverage, MSRV, or documentation jobs.
- Changing release automation or crate publication order.
- Running ignored tests that require live services or credentials.

## Risk

- [ ] Breaking API change: no.
- [x] New CI tool prerequisite: `cargo-nextest`.
- [ ] Feature flag required: no; all existing features remain enabled in Clippy and tests.
- [x] Existing uncommitted edits in `xtask/src/main.rs`, `AGENTS.md`, and `CLAUDE.md` must be preserved.
