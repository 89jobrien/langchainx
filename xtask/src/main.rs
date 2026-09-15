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
    let args = env::args().skip(1).collect::<Vec<_>>();

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    env::set_current_dir(root)?;

    if args.is_empty() {
        print_help(None)?;
        return Ok(());
    }
    if let Some(task) = help_target(&args) {
        print_help(task)?;
        return Ok(());
    }
    validate_task_args(&args)?;

    let sh = Shell::new()?;
    sh.change_dir(root);

    match args.first().map(String::as_str) {
        Some("fmt-check") => gates::fmt_check(&sh),
        Some("clippy") => gates::clippy(&sh),
        Some("audit") => gates::audit(&sh),
        Some("build") => gates::build(&sh),
        Some("test") => gates::test(&sh),
        Some("ci") => gates::ci(&sh),
        Some("pre-commit") => gates::pre_commit(&sh),
        Some("bump") => {
            let level = args.get(1).cloned().unwrap_or_else(|| "patch".to_string());
            bump::bump(root, &level)
        }
        Some(other) => bail!("unknown task: {other}"),
        None => unreachable!("empty argument list handled before dispatch"),
    }
}

fn help_target(args: &[String]) -> Option<Option<&str>> {
    let first = args.first()?;
    if matches!(first.as_str(), "--help" | "-h") {
        return Some(None);
    }
    args.iter()
        .skip(1)
        .any(|arg| matches!(arg.as_str(), "--help" | "-h"))
        .then_some(Some(first))
}

fn validate_task_args(args: &[String]) -> Result<()> {
    let task = args.first().map(String::as_str);
    let max_args = if task == Some("bump") { 2 } else { 1 };
    if args.len() > max_args {
        bail!("unexpected arguments for {}", task.unwrap_or("xtask"));
    }
    Ok(())
}

fn print_help(task: Option<&str>) -> Result<()> {
    if let Some(task) = task {
        let usage = match task {
            "fmt-check" => "cargo xtask fmt-check\n\nRuns cargo fmt --all -- --check.",
            "clippy" => "cargo xtask clippy\n\nRuns cargo clippy --all-features -- -D warnings.",
            "audit" => {
                "cargo xtask audit\n\nRuns cargo deny check advisories with the workspace policy."
            }
            "build" => "cargo xtask build\n\nRuns cargo build --release --all-features.",
            "test" => "cargo xtask test\n\nRuns cargo test --release --all-features.",
            "ci" => "cargo xtask ci\n\nRuns fmt-check, clippy, audit, build, and test.",
            "pre-commit" => "cargo xtask pre-commit\n\nRuns the fmt-check and clippy gates.",
            "bump" => {
                "cargo xtask bump [patch|minor|major|X.Y.Z]\n\nBumps the workspace version; defaults to patch."
            }
            _ => bail!("unknown task: {task}"),
        };
        eprintln!("{usage}");
        return Ok(());
    }

    eprintln!("usage: cargo xtask <task> [--help]");
    eprintln!();
    eprintln!("tasks:");
    eprintln!("  ci           fmt-check + clippy + audit + build + test (mirrors CI exactly)");
    eprintln!("  fmt-check    cargo fmt --all -- --check");
    eprintln!("  clippy       cargo clippy --all-features -- -D warnings");
    eprintln!("  audit        cargo deny check advisories");
    eprintln!("  build        cargo build --release --all-features");
    eprintln!("  test         cargo test --release --all-features");
    eprintln!("  pre-commit   fmt-check + clippy (fast local gate)");
    eprintln!("  bump         bump workspace version (defaults to patch)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_root_and_subcommand_help_without_running_tasks() {
        assert_eq!(help_target(&["--help".to_string()]), Some(None));
        assert_eq!(help_target(&["-h".to_string()]), Some(None));
        assert_eq!(
            help_target(&["clippy".to_string(), "--help".to_string()]),
            Some(Some("clippy"))
        );
        assert_eq!(
            help_target(&[
                "bump".to_string(),
                "patch".to_string(),
                "--help".to_string()
            ]),
            Some(Some("bump"))
        );
        assert_eq!(help_target(&["test".to_string()]), None);
    }

    #[test]
    fn rejects_unexpected_task_arguments() {
        assert!(validate_task_args(&["fmt-check".to_string(), "typo".to_string()]).is_err());
        assert!(
            validate_task_args(&["bump".to_string(), "patch".to_string(), "typo".to_string()])
                .is_err()
        );
        assert!(validate_task_args(&["bump".to_string(), "minor".to_string()]).is_ok());
    }
}
