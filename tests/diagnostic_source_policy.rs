//! Enforces centralized sanitization of diagnostic source attachments.

use std::{fs, path::Path};

const FORBIDDEN_SOURCE_ATTACHMENTS: [&str; 3] =
    ["NamedSource::new", "#[source_code]", ".with_source_code("];

#[test]
fn source_attachments_use_the_central_sanitizer() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations = Vec::new();
    scan_rust_files(workspace, workspace, &mut violations);

    assert!(
        violations.is_empty(),
        "raw diagnostic source attachment bypasses the sanitizer:\n{}",
        violations.join("\n")
    );
}

fn scan_rust_files(workspace: &Path, directory: &Path, violations: &mut Vec<String>) {
    for entry in fs::read_dir(directory).expect("workspace directory must be readable") {
        let entry = entry.expect("workspace entry must be readable");
        let path = entry.path();
        let relative = path
            .strip_prefix(workspace)
            .expect("workspace-relative path");

        if path.is_dir() {
            if matches!(relative.to_str(), Some("target" | ".git"))
                || relative.starts_with("crates/langchainx-diagnostics")
            {
                continue;
            }
            scan_rust_files(workspace, &path, violations);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            if relative == Path::new("tests/diagnostic_source_policy.rs") {
                continue;
            }
            let source = fs::read_to_string(&path).expect("Rust source must be readable");
            for forbidden in FORBIDDEN_SOURCE_ATTACHMENTS {
                if source.contains(forbidden) {
                    violations.push(format!("{}: {forbidden}", relative.display()));
                }
            }
        }
    }
}
