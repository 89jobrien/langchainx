---
title: Workspace Architecture
source_document: arch_workspace
tags: [summary, architecture]
---

## Workspace Architecture

langchainx is a Rust port of LangChain organized as a Cargo workspace.

### Crate Dependency Graph

```text
langchainx (facade)
  +-- langchainx-core (schemas, errors, Tool trait)
  +-- langchainx-llm (LLM trait, backends)
  |     +-- langchainx-core
  +-- langchainx-prompt (templates, formatting macros)
  +-- langchainx-chain (Chain trait, LLMChain, builders)
  |     +-- langchainx-core, langchainx-llm, langchainx-prompt
  |     +-- langchainx-memory, langchainx-output-parsers
  |     +-- langchainx-tools (optional)
  +-- langchainx-agent (AgentExecutor, ConversationalAgent, OpenAiToolAgent)
  |     +-- langchainx-core, langchainx-chain, langchainx-llm
  |     +-- langchainx-memory, langchainx-prompt
  +-- langchainx-memory (SimpleMemory, WindowBuffer)
  +-- langchainx-embedding (Embedder trait, backends)
  +-- langchainx-output-parsers
  +-- langchainx-tools (built-in tools)
  +-- langchainx-loaders (document loaders)
  +-- langchainx-vectorstore (VectorStore trait, backends)
  +-- langchainx-text-splitter
  +-- langchainx-semantic-router
  +-- langchainx-macros (tool!, llm!, prompt!, chain!)
  |     +-- langchainx-core, langchainx-prompt, langchainx-chain
  +-- langchainx-testsuite (development-only contracts and fakes)
```

### Core Traits

- [[LLM-trait]] — `generate`, `invoke`, `stream`
- [[Chain-trait]] — `call`, `invoke`, `execute`, `stream`
- [[Tool-trait]] — `name`, `description`, `parameters`, `run`
- [[Embedder-trait]] — embedding vectors
- [[VectorStore-trait]] — `add_documents`, `similarity_search`

### Pattern

Object-safe async traits use `async-trait`; traits without dynamic dispatch may use native async
methods. Optional backends are feature-gated. The facade crate re-exports runtime components;
`langchainx-testsuite` is consumed directly as a development dependency.
