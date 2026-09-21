# Current Workspace Context Map

The root [[langchainx]] facade exposes focused runtime components. Foundational dependencies flow
through [[langchainx-diagnostics]] and [[langchainx-core]] into [[langchainx-llm]],
[[langchainx-memory]], [[langchainx-output-parsers]], [[langchainx-prompt]],
[[langchainx-embedding]], and [[langchainx-text-splitter]]. Composition and adapter layers are
[[langchainx-chain]], [[langchainx-semantic-router]], [[langchainx-tools]],
[[langchainx-loaders]], [[langchainx-vectorstore]], [[langchainx-agent]], and
[[langchainx-macros]]. Verification and maintenance are owned by [[langchainx-testsuite]] and
[[langchainx-xtask]].

Principal runtime paths are [[llm-chain-flow]], [[agent-execution-flow]], [[retrieval-flow]], and
[[semantic-routing-flow]]. Every node and edge is sourced from current manifests or source at
commit `9b7f18ca21c8f9dc89e842b35bd5cc3337b73af0`.
