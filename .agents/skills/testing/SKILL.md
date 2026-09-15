---
name: testing
description: JOB-257 — FakeLLM, shared conformance contracts, and offline chain/agent tests.
---

<oneliner>
Use deterministic fakes from `langchainx-testsuite` for chain, agent, embedding, tool, and
vector-store tests. Offline conformance and e2e tests run in CI; tests that need live providers,
local services, or external tools are ignored.
</oneliner>

<current-state>
## Current State

The `langchainx-testsuite` crate provides reusable contracts and these fakes:

- `FakeLLM`
- `FakeEmbedder`
- `ScriptedAgent`
- `EchoTool`
- `InMemoryVectorStore`

Root conformance tests live in `tests/conformance_*.rs`. Tier-one integration coverage lives in
`tests/e2e_offline.rs` and requires no network or API key. Tests explicitly marked `#[ignore]`
cover live providers or services.
</current-state>

<fake-llm>
## FakeLLM

```rust
use langchainx_testsuite::fakes::FakeLLM;

let fake = FakeLLM::new(["first response", "second response"]);
assert_eq!(fake.call_count(), 0);
```

`FakeLLM` implements `LLM`, returns queued responses in order from both `generate()` and
`stream()`, and returns an empty response after the queue is exhausted.
</fake-llm>

<writing-tests>
## Writing Offline Chain Tests

```rust
use langchainx::{
    chain::{Chain, LLMChainBuilder},
    fmt_template, message_formatter,
    prompt::HumanMessagePromptTemplate,
    prompt_args, template_fstring,
};
use langchainx_testsuite::fakes::FakeLLM;

#[tokio::test]
async fn llm_chain_uses_fake_response() {
    let fake = FakeLLM::new(["Hello from FakeLLM!"]);
    let prompt = message_formatter![fmt_template!(HumanMessagePromptTemplate::new(
        template_fstring!("{input}", "input")
    ))];
    let chain = LLMChainBuilder::new()
        .llm(fake.clone())
        .prompt(prompt)
        .build()
        .expect("valid chain");

    let result = chain
        .invoke(prompt_args! { "input" => "Hi" })
        .await
        .expect("fake invocation succeeds");

    assert_eq!(result, "Hello from FakeLLM!");
    assert_eq!(fake.call_count(), 1);
}
```
</writing-tests>

<commands>
## Commands

```bash
cargo nextest run --workspace
cargo nextest run --test e2e_offline
cargo nextest run --test 'conformance_*'
cargo test --all-features -- --ignored  # requires the documented external prerequisites
```
</commands>

<rules>
## Testing Rules

- Use fakes for deterministic unit, conformance, and offline e2e tests.
- Never access cloud APIs from the default CI test suite.
- Keep live-provider tests marked `#[ignore]` and document their required environment variables.
- Add shared trait assertions to `langchainx-testsuite::contracts`, not to every implementation.
- Verify observable behavior and call counts rather than implementation details.
</rules>
