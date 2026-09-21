//! bump — bump the workspace version in the root Cargo.toml.
//!
//! Usage: cargo xtask bump <patch|minor|major|X.Y.Z>

use anyhow::{Result, bail};
use langchainx_diagnostics::{Diagnostic, miette};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
enum VersionError {
    #[error("unknown version bump level: {level}")]
    #[diagnostic(
        code(xtask::version::unknown_level),
        help("use patch, minor, major, or an exact X.Y.Z version")
    )]
    UnknownLevel { level: String },
}

/// Updates the workspace version using a bump level or exact semantic version.
pub fn bump(root: &Path, level: &str) -> Result<()> {
    let manifest_path = root.join("Cargo.toml");
    let content = fs::read_to_string(&manifest_path)?;

    let current = parse_workspace_version(&content).ok_or_else(|| {
        anyhow::anyhow!("could not find [workspace.package] version in Cargo.toml")
    })?;

    let next = if level.contains('.') {
        // exact version passed (e.g. "1.2.3")
        parse_semver(level).map_err(|_| {
            anyhow::anyhow!("'{level}' is not a valid semver (expected X.Y.Z or patch|minor|major)")
        })?;
        level.to_string()
    } else {
        let (major, minor, patch) = parse_semver(&current)?;
        match level {
            "patch" => format!("{major}.{minor}.{}", patch + 1),
            "minor" => format!("{major}.{}.0", minor + 1),
            "major" => format!("{}.0.0", major + 1),
            other => {
                return Err(VersionError::UnknownLevel {
                    level: other.to_owned(),
                }
                .into());
            }
        }
    };

    let updated = content.replacen(
        &format!("version = \"{current}\""),
        &format!("version = \"{next}\""),
        1,
    );

    if updated == content {
        bail!("version string not found in Cargo.toml — nothing changed");
    }

    fs::write(&manifest_path, updated)?;
    println!("version bumped {current} → {next}");
    Ok(())
}

fn parse_workspace_version(content: &str) -> Option<String> {
    let mut in_workspace_package = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "[workspace.package]" {
            in_workspace_package = true;
            continue;
        }
        if in_workspace_package {
            if trimmed.starts_with('[') {
                break;
            }
            if let Some(v) = trimmed.strip_prefix("version = \"")
                && let Some(v) = v.strip_suffix('"')
            {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn parse_semver(v: &str) -> Result<(u64, u64, u64)> {
    let parts: Vec<&str> = v.split('.').collect();
    if parts.len() != 3 {
        bail!("version {v:?} is not semver (expected X.Y.Z)");
    }
    Ok((parts[0].parse()?, parts[1].parse()?, parts[2].parse()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_toml(tmp: &TempDir, version: &str) -> std::path::PathBuf {
        let path = tmp.path().join("Cargo.toml");
        fs::write(
            &path,
            format!(
                "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"{version}\"\nedition = \"2024\"\n"
            ),
        )
        .unwrap();
        tmp.path().to_path_buf()
    }

    #[test]
    fn patch_bump() {
        let tmp = TempDir::new().unwrap();
        let root = make_toml(&tmp, "0.4.5");
        bump(&root, "patch").unwrap();
        let content = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(content.contains("version = \"0.4.6\""));
    }

    #[test]
    fn minor_bump() {
        let tmp = TempDir::new().unwrap();
        let root = make_toml(&tmp, "0.4.5");
        bump(&root, "minor").unwrap();
        let content = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(content.contains("version = \"0.5.0\""));
    }

    #[test]
    fn major_bump() {
        let tmp = TempDir::new().unwrap();
        let root = make_toml(&tmp, "0.4.5");
        bump(&root, "major").unwrap();
        let content = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(content.contains("version = \"1.0.0\""));
    }

    #[test]
    fn exact_version() {
        let tmp = TempDir::new().unwrap();
        let root = make_toml(&tmp, "0.4.5");
        bump(&root, "1.0.0").unwrap();
        let content = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(content.contains("version = \"1.0.0\""));
    }

    #[test]
    fn unknown_level_errors() {
        let tmp = TempDir::new().unwrap();
        let root = make_toml(&tmp, "0.4.5");
        assert!(bump(&root, "bogus").is_err());
    }

    #[test]
    fn version_errors_render_actionable_context() {
        let tmp = TempDir::new().unwrap();
        let root = make_toml(&tmp, "0.4.5");
        let error = bump(&root, "bogus").expect_err("unknown level must fail");
        let version_error = error
            .downcast_ref::<VersionError>()
            .expect("typed version diagnostic");

        assert!(version_error.to_string().contains("bogus"));
        assert!(langchainx_diagnostics::Diagnostic::code(version_error).is_some());
        assert!(langchainx_diagnostics::Diagnostic::help(version_error).is_some());
    }
}
