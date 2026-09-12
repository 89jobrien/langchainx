//! xtask — workspace dev-tool binary.
//!
//! | Module  | Responsibility                                        |
//! |---------|-------------------------------------------------------|
//! | `gates` | Quality gates: fmt-check, clippy, build, test, ci     |
//! | `bump`  | Semver version bump in workspace Cargo.toml           |

use anyhow::{Result, bail};
use langchainx_diagnostics::miette;
use std::{env, path::Path};
use xshell::Shell;

mod bump;
pub mod checkpoint;
mod gates;
mod report;
#[allow(dead_code)] // Session helpers are exercised by tests but not yet wired into the xtask CLI.
pub(crate) mod session;
pub(crate) mod trace;

fn main() -> miette::Result<()> {
    run().map_err(report::main_report)
}

fn run() -> Result<()> {
    let task = env::args().nth(1);

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    env::set_current_dir(root)?;

    let sh = Shell::new()?;
    sh.change_dir(root);

    match task.as_deref() {
        Some("fmt-check") => gates::fmt_check(&sh),
        Some("clippy") => gates::clippy(&sh),
        Some("audit") => gates::audit(&sh),
        Some("build") => gates::build(&sh),
        Some("test") => gates::test(&sh),
        Some("ci") => gates::ci(&sh),
        Some("pre-commit") => gates::pre_commit(&sh),
        Some("bump") => {
            let level = env::args().nth(2).unwrap_or_else(|| "patch".to_string());
            bump::bump(root, &level)
        }
        Some(other) => bail!("unknown task: {other}"),
        None => {
            eprintln!("usage: cargo xtask <task>");
            eprintln!();
            eprintln!("tasks:");
            eprintln!(
                "  ci           fmt-check + clippy + audit + build + test  (mirrors CI exactly)"
            );
            eprintln!("  fmt-check    cargo fmt --check");
            eprintln!("  clippy       cargo clippy --all-features -D warnings");
            eprintln!("  audit        cargo audit (with known advisory ignores)");
            eprintln!("  build        cargo build --release --all-features");
            eprintln!("  test         cargo test --release --all-features");
            eprintln!("  pre-commit   fmt-check + clippy (fast local gate)");
            eprintln!("  bump         bump workspace version (patch|minor|major|X.Y.Z)");
            Ok(())
        }
    }
}
