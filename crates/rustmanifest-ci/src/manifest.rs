// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Reader for the repository manifest — the single source of truth.

use std::{fs, path::Path};

use masterror::{AppResult, ResultExt as _};
use toml::Value;

/// Toolchain used when the manifest does not declare `rust-version`.
pub const DEFAULT_MSRV: &str = "stable";

/// Binary name used when no `[[bin]]` target can be found in the workspace.
pub const DEFAULT_BINARY: &str = "rustmanifest";

/// Values read from `Cargo.toml` and embedded into generated files.
#[derive(Debug)]
pub struct Manifest {
    msrv:   Option<String>,
    binary: Option<String>
}

impl Manifest {
    /// Reads the workspace manifest and, when present, member manifests.
    ///
    /// # Errors
    ///
    /// Returns an error when the root manifest cannot be read or parsed.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::manifest::Manifest;
    ///
    /// let manifest = Manifest::parse("[workspace.package]\nrust-version = \"1.90\"\n").unwrap();
    /// assert_eq!(manifest.msrv(), "1.90");
    /// ```
    pub fn load(root: &Path) -> AppResult<Self> {
        let path = root.join("Cargo.toml");
        let Ok(text) = fs::read_to_string(&path) else {
            return Ok(Self {
                msrv:   None,
                binary: None
            });
        };
        let manifest = Self::parse(&text)?;
        let binary = manifest.binary.or_else(|| find_binary(root));
        Ok(Self {
            msrv: manifest.msrv,
            binary
        })
    }

    /// Parses manifest text without touching the filesystem.
    ///
    /// # Errors
    ///
    /// Returns an error when the text is not valid TOML.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::manifest::Manifest;
    ///
    /// assert!(Manifest::parse("not = [valid").is_err());
    /// ```
    pub fn parse(text: &str) -> AppResult<Self> {
        let value: Value = toml::from_str(text).context("parsing Cargo.toml")?;
        let msrv = value
            .get("workspace")
            .and_then(|workspace| workspace.get("package"))
            .or_else(|| value.get("package"))
            .and_then(|package| package.get("rust-version"))
            .and_then(|version| version.as_str())
            .map(str::to_owned);
        let binary = value
            .get("bin")
            .and_then(Value::as_array)
            .and_then(|bins| bins.first())
            .and_then(|bin| bin.get("name"))
            .and_then(|name| name.as_str())
            .map(str::to_owned);
        Ok(Self {
            msrv,
            binary
        })
    }

    /// Returns the declared MSRV or the stable fallback.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::manifest::Manifest;
    ///
    /// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
    /// assert_eq!(manifest.msrv(), "stable");
    /// ```
    #[must_use]
    pub fn msrv(&self) -> &str {
        self.msrv.as_deref().unwrap_or(DEFAULT_MSRV)
    }

    /// Returns the discovered binary name or the conventional fallback.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::manifest::Manifest;
    ///
    /// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
    /// assert_eq!(manifest.binary(), "rustmanifest");
    /// ```
    #[must_use]
    pub fn binary(&self) -> &str {
        self.binary.as_deref().unwrap_or(DEFAULT_BINARY)
    }
}

fn find_binary(root: &Path) -> Option<String> {
    let root_manifest = fs::read_to_string(root.join("Cargo.toml")).ok()?;
    let value: Value = toml::from_str(&root_manifest).ok()?;
    let members = value
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(Value::as_array)?;
    let mut names: Vec<String> = Vec::new();
    for member in members {
        let Some(directory) = member.as_str() else {
            continue;
        };
        let path = root.join(directory).join("Cargo.toml");
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(value) = toml::from_str::<Value>(&text) else {
            continue;
        };
        let Some(bins) = value.get("bin").and_then(Value::as_array) else {
            continue;
        };
        for bin in bins {
            if let Some(name) = bin.get("name").and_then(|name| name.as_str()) {
                if name == DEFAULT_BINARY {
                    return Some(name.to_owned());
                }
                names.push(name.to_owned());
            }
        }
    }
    (names.len() == 1).then(|| names.remove(0))
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_BINARY, DEFAULT_MSRV, Manifest};

    #[test]
    fn workspace_msrv_wins_over_package_msrv() {
        let text = concat!(
            "[workspace.package]\nrust-version = \"1.95\"\n",
            "[package]\nrust-version = \"1.80\"\n"
        );
        let manifest = Manifest::parse(text).unwrap();
        assert_eq!(manifest.msrv(), "1.95");
    }

    #[test]
    fn missing_values_fall_back() {
        let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
        assert_eq!(manifest.msrv(), DEFAULT_MSRV);
        assert_eq!(manifest.binary(), DEFAULT_BINARY);
    }

    #[test]
    fn root_binary_is_read_from_manifest() {
        let manifest =
            Manifest::parse("[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n").unwrap();
        assert_eq!(manifest.binary(), "tool");
    }

    #[test]
    fn invalid_toml_is_rejected() {
        assert!(Manifest::parse("not = [valid").is_err());
    }

    #[test]
    fn load_missing_manifest_returns_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = Manifest::load(dir.path()).unwrap();
        assert_eq!(manifest.msrv(), DEFAULT_MSRV);
        assert_eq!(manifest.binary(), DEFAULT_BINARY);
    }

    #[test]
    fn load_reads_manifest_and_finds_workspace_binary() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers=[\"crates/cli\"]\n[workspace.package]\nrust-version=\"1.90\"\n"
        )
        .unwrap();
        let cli = dir.path().join("crates/cli");
        std::fs::create_dir_all(cli.join("src")).unwrap();
        std::fs::write(
            cli.join("Cargo.toml"),
            "[package]\nname=\"cli\"\n[[bin]]\nname=\"rustmanifest\"\npath=\"src/main.rs\"\n"
        )
        .unwrap();
        let manifest = Manifest::load(dir.path()).unwrap();
        assert_eq!(manifest.msrv(), "1.90");
        assert_eq!(manifest.binary(), "rustmanifest");
    }

    #[test]
    fn load_finds_single_unique_workspace_binary() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers=[\"crates/tool\"]\n"
        )
        .unwrap();
        let tool = dir.path().join("crates/tool");
        std::fs::create_dir_all(&tool).unwrap();
        std::fs::write(
            tool.join("Cargo.toml"),
            "[[bin]]\nname=\"my-tool\"\npath=\"src/main.rs\"\n"
        )
        .unwrap();
        let manifest = Manifest::load(dir.path()).unwrap();
        assert_eq!(manifest.binary(), "my-tool");
    }

    #[test]
    fn load_rejects_invalid_toml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "not = [valid").unwrap();
        assert!(Manifest::load(dir.path()).is_err());
    }

    #[test]
    fn load_ignores_unusable_workspace_members() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers=[1,\"missing\",\"bad\",\"nobin\",\"many/a\",\"many/b\"]\n"
        )
        .unwrap();
        let bad = dir.path().join("bad");
        std::fs::create_dir_all(&bad).unwrap();
        std::fs::write(bad.join("Cargo.toml"), "not = [valid").unwrap();
        let nobin = dir.path().join("nobin");
        std::fs::create_dir_all(&nobin).unwrap();
        std::fs::write(nobin.join("Cargo.toml"), "[package]\nname=\"nobin\"\n").unwrap();
        let many_a = dir.path().join("many/a");
        let many_b = dir.path().join("many/b");
        std::fs::create_dir_all(&many_a).unwrap();
        std::fs::create_dir_all(&many_b).unwrap();
        std::fs::write(
            many_a.join("Cargo.toml"),
            "[[bin]]\nname=\"a\"\npath=\"src/main.rs\"\n"
        )
        .unwrap();
        std::fs::write(
            many_b.join("Cargo.toml"),
            "[[bin]]\nname=\"b\"\npath=\"src/main.rs\"\n"
        )
        .unwrap();
        let manifest = Manifest::load(dir.path()).unwrap();
        assert_eq!(manifest.binary(), DEFAULT_BINARY);
    }
}
