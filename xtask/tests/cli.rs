//! Black-box tests for xtask help handling and argument validation.

use std::process::Command;

fn xtask() -> Command {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
}

#[test]
fn trailing_help_does_not_execute_bump() {
    let output = xtask()
        .args(["bump", "patch", "--help"])
        .output()
        .expect("xtask runs");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cargo xtask bump"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("version bumped"));
}

#[test]
fn unknown_task_help_returns_failure() {
    let output = xtask()
        .args(["unknown", "--help"])
        .output()
        .expect("xtask runs");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown task"));
}

#[test]
fn unexpected_arguments_return_failure() {
    let output = xtask()
        .args(["fmt-check", "unexpected"])
        .output()
        .expect("xtask runs");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected arguments"));
}
