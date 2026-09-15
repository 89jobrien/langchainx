---
status: done
---

# Document Loaders Implementation Record

**Date:** 2026-05-03
**Design docs:** `docs/plans/2026-05-03-document-loaders-wave1.md`,
`docs/plans/2026-05-03-document-loaders-wave2.md`
**Issues:** #15, #16, #17, #18, #19, #20

## Outcome

The loader work was completed in `crates/langchainx-loaders/src/`. The final implementation uses
a mostly flat module layout rather than the nested paths proposed originally.

| Loader | Source | Feature |
|---|---|---|
| Markdown | `crates/langchainx-loaders/src/markdown_loader.rs` | always available |
| JSON/JSONL | `crates/langchainx-loaders/src/json_loader.rs` | always available |
| Sitemap | `crates/langchainx-loaders/src/sitemap_loader.rs` | `sitemap` |
| RSS | `crates/langchainx-loaders/src/rss_loader.rs` | `rss` |
| Obsidian | `crates/langchainx-loaders/src/obsidian_loader.rs` | always available |
| Google Drive | `crates/langchainx-loaders/src/google_drive_loader/` | `google-drive` |

All loaders implement the shared `Loader` trait from
`crates/langchainx-loaders/src/document_loader.rs`. The crate exports its public loader surface
from `crates/langchainx-loaders/src/lib.rs`.

## Validation

```bash
cargo nextest run -p langchainx-loaders
cargo clippy -p langchainx-loaders --all-features -- -D warnings
```
