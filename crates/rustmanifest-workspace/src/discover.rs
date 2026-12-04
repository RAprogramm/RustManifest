// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Discovers workspace crates and their publishability from Cargo manifests.

use std::{
    fs,
    path::{Path, PathBuf}
};

use masterror::{AppResult, ResultExt as _};
use toml::Value;

/// One crate discovered in a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceCrate {
    /// Cargo package name.
    pub name:    String,
    /// Path to the crate directory relative to the workspace root.
    pub path:    PathBuf,
    /// Whether the crate is publishable (`publish != false` and not empty).
    pub publish: bool,
    /// Workspace-internal dependency names (normal + build dependencies).
    pub deps:    Vec<String>
}

/// Discovers crates in the workspace rooted at `root`.
///
/// Returns crates in workspace member order. Publishability is derived from
/// package `publish` (including workspace inheritance). Internal dependencies
/// are collected from normal and build dependencies that resolve to workspace
/// members.
///
/// # Errors
///
/// Returns an error when manifests cannot be read or parsed.
pub fn discover(root: &Path) -> AppResult<Vec<WorkspaceCrate>> {
    let root_text =
        fs::read_to_string(root.join("Cargo.toml")).context("reading workspace Cargo.toml")?;
    let root_value: Value = toml::from_str(&root_text).context("parsing workspace Cargo.toml")?;
    let ws_publish = workspace_publish(&root_value);
    let members = workspace_members(&root_value);
    let mut crates = Vec::with_capacity(members.len().max(1));
    let mut names = Vec::with_capacity(members.len().max(1));
    if members.is_empty() {
        if let Some(name) = package_name(&root_value) {
            names.push(name.clone());
            crates.push((name, ".".to_owned(), root_value.clone()));
        }
    } else {
        for member in &members {
            let path = root.join(member);
            let manifest_path = path.join("Cargo.toml");
            let text = fs::read_to_string(&manifest_path)
                .context(format!("reading {}", manifest_path.display()))?;
            let value: Value =
                toml::from_str(&text).context(format!("parsing {}", manifest_path.display()))?;
            let Some(name) = package_name(&value) else {
                continue;
            };
            names.push(name.clone());
            crates.push((name, member.clone(), value));
        }
    }
    let mut out = Vec::with_capacity(crates.len());
    for (name, rel, value) in &crates {
        let publish = package_publish(value, ws_publish);
        let deps = internal_deps(value, &names);
        out.push(WorkspaceCrate {
            name: name.clone(),
            path: PathBuf::from(rel),
            publish,
            deps
        });
    }
    Ok(out)
}

fn workspace_members(root: &Value) -> Vec<String> {
    root.get("workspace")
        .and_then(|ws| ws.get("members"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn workspace_publish(root: &Value) -> bool {
    root.get("workspace")
        .and_then(|ws| ws.get("package"))
        .and_then(|pkg| pkg.get("publish"))
        .map_or(true, publish_value)
}

fn package_name(value: &Value) -> Option<String> {
    value
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn package_publish(value: &Value, ws_publish: bool) -> bool {
    let Some(pkg) = value.get("package") else {
        return false;
    };
    match pkg.get("publish") {
        Some(Value::Boolean(b)) => *b,
        Some(Value::Array(arr)) => !arr.is_empty(),
        Some(Value::Table(t)) if t.get("workspace").and_then(Value::as_bool) == Some(true) => {
            ws_publish
        }
        Some(_) => ws_publish,
        None => ws_publish
    }
}

fn publish_value(value: &Value) -> bool {
    match value {
        Value::Boolean(b) => *b,
        Value::Array(arr) => !arr.is_empty(),
        _ => true
    }
}

fn internal_deps(value: &Value, names: &[String]) -> Vec<String> {
    let mut deps = Vec::new();
    for key in ["dependencies", "build-dependencies"] {
        let Some(table) = value.get(key).and_then(Value::as_table) else {
            continue;
        };
        for (dep_name, dep_value) in table {
            let pkg = dep_value
                .as_table()
                .and_then(|t| t.get("package"))
                .and_then(Value::as_str)
                .unwrap_or(dep_name);
            let canonical = pkg.replace('-', "_");
            if let Some(found) = names
                .iter()
                .find(|n| *n == pkg || n.replace('-', "_") == canonical)
            {
                if !deps.contains(found) {
                    deps.push(found.clone());
                }
            }
        }
    }
    deps.sort();
    deps
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::discover;

    fn write(path: &std::path::Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    #[test]
    fn discovers_publishable_and_internal_deps() {
        let dir = tempfile::tempdir().unwrap();
        write(
            dir.path().join("Cargo.toml").as_path(),
            r#"
[workspace]
members = ["crates/a", "crates/b", "crates/c"]
[workspace.package]
publish = true
"#
        );
        write(
            dir.path().join("crates/a/Cargo.toml").as_path(),
            "[package]\nname=\"a\"\nversion=\"0.1.0\"\npublish=false\n"
        );
        write(
            dir.path().join("crates/b/Cargo.toml").as_path(),
            "[package]\nname=\"b\"\nversion=\"0.1.0\"\n[dependencies]\na={path=\"../a\"}\n"
        );
        write(
            dir.path().join("crates/c/Cargo.toml").as_path(),
            "[package]\nname=\"c\"\nversion=\"0.1.0\"\n[dependencies]\nb={workspace=true}\n"
        );
        let crates = discover(dir.path()).unwrap();
        assert_eq!(crates.len(), 3);
        assert!(!crates[0].publish);
        assert!(crates[1].publish);
        assert_eq!(crates[1].deps, vec!["a"]);
        assert_eq!(crates[2].deps, vec!["b"]);
    }
}
