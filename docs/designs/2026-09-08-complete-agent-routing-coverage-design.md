# Design: Complete Agent Routing Coverage

## Goal

Make the repository-local agents classify and answer questions for every major workspace component already exposed by langchainx.

## Approved Approach

Plan and ship agent routing independently, reusing existing skills where they already cover a component and adding only missing component skills.

## Context Map

### Files to Modify

| File | Purpose | Change |
| --- | --- | --- |
| `.agents/langchainx.json` | Parent intent classifier | Add missing component intents |
| `.agents/langchainx_chatter.json` | Child response schema | Accept the same complete component set |
| `.agents/AGENTS.md` | Project skill index | List the new component skills |
| `.agents/skills/output-parsers/SKILL.md` | Output-parser guidance | Document current parser APIs and examples |
| `.agents/skills/text-splitters/SKILL.md` | Splitter guidance | Document splitter selection and options |
| `.agents/skills/semantic-router/SKILL.md` | Router guidance | Document route, index, threshold, and builder patterns |
| `.agents/skills/macros/SKILL.md` | Macro guidance | Document `tool!`, `llm!`, `prompt!`, and `chain!` |

### Dependencies

- `fundamentals` continues to cover basic prompt and chain construction.
- `llm-backends` continues to cover provider-specific LLM construction.
- Source-of-truth APIs remain in the existing component crates; skills do not create runtime dependencies.

### Test Coverage

- The two agent JSON files have schemas but no repository-local conformance test.
- `personal_agentlint_check` is the validation boundary for schema and documentation consistency.

## Crate Ownership

- **Owner**: repository-local `.agents` configuration; no Rust crate changes.
- **Affected crates**: none.

## Public API

No Rust public API changes are introduced.

The final intent/component vocabulary is:

```text
llm, prompt, chain, agent, embedding, vectorstore, document_loader,
output_parser, text_splitter, semantic_router, tool, memory, macro, unknown
```

## Data Flow

1. The parent agent classifies `user_query` into the complete component vocabulary.
2. Supported requests route to `langchainx_chatter` with the original query.
3. The child identifies the owning crate, source path, example, feature flag, and actionable response.

## Hexagonal Boundaries

- Agent JSON remains the orchestration adapter.
- Skills remain documentation-only knowledge adapters grounded in current source APIs.

## Out of Scope

- Changing runtime Rust APIs.
- Adding new LLM providers or framework components.
- Automatically executing examples or live-provider calls.

## Risk

- [ ] Breaking API change: no.
- [ ] New external dependency: no.
- [ ] Feature flag required: no.
- [x] Existing uncommitted edits in `.agents/AGENTS.md` must be preserved during implementation.
