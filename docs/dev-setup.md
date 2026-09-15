# Developer Setup

## Prerequisites

- Rust (stable toolchain)
- [`rust-script`](https://rust-script.org/) — used for secret resolution
- [`op`](https://developer.1password.com/docs/cli/) — 1Password CLI (optional but recommended)
- Nushell (for loading `.nuenv`)

## Environment Variables

Secrets and configuration are resolved by `.nuenv`. Source it manually after entering the project,
or configure a trusted per-directory Nushell hook to source it.

### How it works

`.nuenv` runs `scripts/resolve-env.rs`, a `rust-script` program. Existing environment values are
preserved; otherwise each variable uses its configured source:

- **1Password plugin** (`op plugin run`) for services configured with a plugin, such as OpenAI
- **1Password vault** (`op read`) for custom vault items
- **Default** for non-secret local service URLs and development settings

Sources do not cascade: if a configured 1Password source is unavailable, that variable is loaded
as an empty string.

The script prints `KEY=value` lines which `.nuenv` loads into the shell environment.

### Setup

1. Copy the example env file:

    ```sh
    cp .nuenv.example .nuenv
    ```

2. Update `scripts/resolve-env.rs` with your 1Password vault item names/paths. The
   `op://Personal/<item>/<field>` refs must match your vault.

3. For services with a configured op plugin, ensure the plugin is set up:

    ```sh
    op plugin init openai   # example
    ```

4. Enter the project directory and source `.nuenv`:

    ```sh
    source .nuenv
    ```

### Adding a new variable

Add a row to the `vars` table in `scripts/resolve-env.rs`:

```rust
Var { name: "MY_API_KEY", source: Source::Op("op://Personal/<item>/credential") },
```

Source variants:

| Variant                              | When to use                               |
| ------------------------------------ | ----------------------------------------- |
| `Source::Plugin { plugin, env_var }` | Service has a configured `op plugin`      |
| `Source::Op(ref)`                    | Secret lives in a 1Password vault item    |
| `Source::Default(value)`             | Non-secret config with a sensible default |

### Without 1Password

If `op` is not available, all `Source::Op` and `Source::Plugin` vars resolve to empty strings.
Set them manually before running:

```sh
$env.OPENAI_API_KEY = "sk-..."
```

Or export them from your shell profile.

## Running tests

```sh
# Unit tests (no external services required)
cargo test --all-features

# Integration tests (require live services)
cargo test --all-features --test e2e_local_llm   # requires Ollama running
```

## Workspace tasks

The `cargo xtask` alias exposes the maintained development gates. Run `cargo xtask --help` or
`cargo xtask <task> --help` for built-in usage.

| Task | Behavior |
|---|---|
| `fmt-check` | Run `cargo fmt --all -- --check` |
| `clippy` | Run Clippy with all features and deny warnings |
| `audit` | Run `cargo deny check advisories` with `deny.toml` |
| `build` | Build the release profile with all features |
| `test` | Test the release profile with all features |
| `ci` | Run format, Clippy, audit, build, and test gates |
| `pre-commit` | Run the format and Clippy gates |
| `bump [level]` | Bump by `patch`, `minor`, `major`, or an exact version; defaults to `patch` |

## Feature flags

Most integrations are opt-in via Cargo feature flags. Key flags:

| Flag                    | Enables                                  |
| ----------------------- | ---------------------------------------- |
| `postgres`              | pgvector vectorstore + SQLDatabaseChain  |
| `qdrant`                | Qdrant vectorstore                       |
| `surrealdb`             | SurrealDB vectorstore                    |
| `ollama`                | Ollama LLM + embeddings                  |
| `fastembed`             | Local FastEmbed embeddings               |
| `mistralai`             | MistralAI embeddings                     |
| `git`                   | Git commit document loader               |
| `lopdf` / `pdf-extract` | PDF document loaders                     |
| `html-to-markdown`      | HTML→Markdown loader                     |
| `tree-sitter`           | Source code loader                       |
| `rss`                   | RSS feed loader                          |
| `sitemap`               | Sitemap loader                           |

Build a debug profile with all features:

```sh
cargo build --all-features
```
