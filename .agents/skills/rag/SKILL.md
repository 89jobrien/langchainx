---
name: rag
description: VectorStore trait, Embedder trait, Retriever, document loaders, and ConversationalRetrieverChain.
---

<oneliner>
RAG pipeline: load documents → embed → store in VectorStore → wrap in Retriever →
pass to ConversationalRetrieverChainBuilder. Optional backends are enabled with feature flags.
</oneliner>

<embedder-trait>
## Embedder Trait

```rust
#[async_trait]
pub trait Embedder: Send + Sync {
    async fn embed_documents(&self, documents: &[String]) -> Result<Vec<Vec<f64>>, EmbedderError>;
    async fn embed_query(&self, text: &str) -> Result<Vec<f64>, EmbedderError>;
}
```

Available embedders:

| Backend           | Struct              | Feature     |
| ----------------- | ------------------- | ----------- |
| OpenAI            | `OpenAiEmbedder`    | (default)   |
| Ollama            | `OllamaEmbedder`    | `ollama`    |
| FastEmbed (local) | `FastEmbed`         | `fastembed` |
| MistralAI         | `MistralAIEmbedder` | `mistralai` |

</embedder-trait>

<vectorstore-trait>
## VectorStore Trait

```rust
#[async_trait]
pub trait VectorStore: Send + Sync {
    type Options;
    async fn add_documents(&self, docs: &[Document], opt: &Self::Options)
        -> Result<Vec<String>, VectorStoreError>;
    async fn similarity_search(&self, query: &str, limit: usize, opt: &Self::Options)
        -> Result<Vec<Document>, VectorStoreError>;
}
```

Use the `add_documents!` and `similarity_search!` macros for ergonomic default options:

```rust
use langchainx::{add_documents, similarity_search};

add_documents!(store, &docs).await?;
let results = similarity_search!(store, "query text", 5).await?;
```

</vectorstore-trait>

<retriever>
## Retriever

Wraps a VectorStore for use in chains:

```rust
use langchainx::vectorstore::Retriever;

let retriever = Retriever::new(vector_store, 5);  // 5 = num docs to retrieve
```

</retriever>

<full-rag-pipeline>
## Full RAG Pipeline (Postgres/pgvector example)

```rust
// Cargo.toml: langchainx = { version = "0.4", features = ["postgres"] }
use langchainx::{
    add_documents,
    chain::{Chain, ConversationalRetrieverChainBuilder},
    embedding::openai::OpenAiEmbedder,
    llm::openai::OpenAI,
    memory::SimpleMemory,
    prompt_args,
    schemas::Document,
    vectorstore::{pgvector::StoreBuilder, Retriever, VecStoreOptions, VectorStore},
};

let embedder = OpenAiEmbedder::default();
let documents = vec![Document::new("A document to index")];

let store = StoreBuilder::new()
    .embedder(embedder)
    .connection_url("postgres://...")
    .build()
    .await?;

// Index documents
add_documents!(store, &documents).await?;

// Build retrieval chain
let retriever = Retriever::new(store, 5);
let chain = ConversationalRetrieverChainBuilder::new()
    .llm(OpenAI::default())
    .retriever(retriever)
    .memory(SimpleMemory::new().into())
    .build()?;

let answer = chain.invoke(prompt_args! {
    "question" => "Summarize the key points."
}).await?;
```

</full-rag-pipeline>

<document-loaders>
## Document Loaders

All implement `Loader` returning `Stream<Item = Result<Document, LoaderError>>`.

```rust
use futures::StreamExt;
use langchainx::document_loaders::{CsvLoader, HtmlLoader, Loader, TextLoader};

let mut stream = TextLoader::new("Document text").load().await?;
while let Some(doc) = stream.next().await {
    let doc = doc?;
    println!("{}", doc.page_content);
}
```

Feature-gated loaders: `PdfLoader` (`lopdf`/`pdf-extract`), `GitCommitLoader` (`git`),
`HtmlToMarkdownLoader` (`html-to-markdown`), `SourceCodeLoader` (`tree-sitter`),
`RssLoader` (`rss`), `SitemapLoader` (`sitemap`), and `GoogleDriveLoader` (`google-drive` on
`langchainx-loaders`).
</document-loaders>
