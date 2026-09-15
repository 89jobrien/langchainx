#!/usr/bin/env rust-script
//! Resolve langchainx environment variables from 1Password and print them
//! as `KEY=value` lines suitable for `source`ing in nushell.
//!
//! Usage (in .nuenv):
//!   rust-script scripts/resolve-env.rs | lines | parse "{k}={v}"
//!       | reduce -f {} { |row, vars| $vars | upsert $row.k $row.v } | load-env
//!
//! ```cargo
//! [dependencies]
//! which = "6"
//! ```

use std::process::Command;

enum Source<'a> {
    Plugin { plugin: &'a str, env_var: &'a str },
    Op(&'a str),
    Default(&'a str),
}

struct Var<'a> {
    name: &'a str,
    source: Source<'a>,
}

fn op_available() -> bool {
    which::which("op").is_ok()
}

fn try_op(ref_path: &str) -> Option<String> {
    if !op_available() {
        return None;
    }
    let out = Command::new("op").args(["read", ref_path]).output().ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

fn try_op_plugin(plugin: &str, env_var: &str) -> Option<String> {
    if !op_available() {
        return None;
    }
    let out = Command::new("op")
        .args(["plugin", "run", "--", plugin, "env"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once('=')?;
            if k == env_var {
                Some(v.to_string())
            } else {
                None
            }
        })
}

fn main() {
    let vars: &[Var] = &[
        // ── LLM backends ─────────────────────────────────────────────────────
        Var {
            name: "OPENAI_API_KEY",
            source: Source::Plugin {
                plugin: "openai",
                env_var: "OPENAI_API_KEY",
            },
        },
        Var {
            name: "CLAUDE_API_KEY",
            source: Source::Op("op://Personal/Anthropic API Key/credential"),
        },
        Var {
            name: "DEEPSEEK_API_KEY",
            source: Source::Op("op://Personal/DeepSeek/credential"),
        },
        Var {
            name: "QWEN_API_KEY",
            source: Source::Op("op://Personal/Qwen/credential"),
        },
        Var {
            name: "MISTRAL_API_KEY",
            source: Source::Op("op://Personal/MistralAI/credential"),
        },
        // ── Vector stores ─────────────────────────────────────────────────────
        Var {
            name: "PGVECTOR_CONNECTION_STRING",
            source: Source::Default("postgresql://localhost:5432/langchainx"),
        },
        Var {
            name: "DATABASE_URL",
            source: Source::Default("sqlite::memory:"),
        },
        // ── Tools ─────────────────────────────────────────────────────────────
        Var {
            name: "SERPAPI_API_KEY",
            source: Source::Op("op://Personal/SerpAPI/credential"),
        },
        Var {
            name: "WOLFRAM_APP_ID",
            source: Source::Op("op://Personal/Wolfram/credential"),
        },
        // ── Dev / test ────────────────────────────────────────────────────────
        Var {
            name: "RUST_LOG",
            source: Source::Default("langchainx=debug"),
        },
    ];

    for var in vars {
        // skip if already set in environment
        if std::env::var(var.name).is_ok() {
            continue;
        }

        let value = match &var.source {
            Source::Plugin { plugin, env_var } => {
                try_op_plugin(plugin, env_var).unwrap_or_default()
            }
            Source::Op(r) => try_op(r).unwrap_or_default(),
            Source::Default(v) => v.to_string(),
        };

        println!("{}={}", var.name, value);
    }
}
