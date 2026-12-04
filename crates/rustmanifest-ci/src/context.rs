// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Values shared by the renderers during one generation pass.

use crate::manifest::Manifest;

/// Provider-specific context derived from the repository manifest.
#[derive(Debug)]
pub struct Context<'a> {
    /// Manifest values read from `Cargo.toml`.
    pub manifest:      &'a Manifest,
    /// Path of the main CI file used as the validation target.
    pub workflow_path: &'a str
}

impl<'a> Context<'a> {
    /// Creates a context for a provider and its main file path.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::{context::Context, manifest::Manifest};
    ///
    /// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
    /// let context = Context {
    ///     manifest:      &manifest,
    ///     workflow_path: ".github/workflows"
    /// };
    /// assert_eq!(
    ///     context.expand("{workflow}/ci.yml"),
    ///     ".github/workflows/ci.yml"
    /// );
    /// ```
    #[must_use]
    pub const fn new(manifest: &'a Manifest, workflow_path: &'a str) -> Self {
        Self {
            manifest,
            workflow_path
        }
    }

    /// Replaces catalog placeholders with manifest and provider values.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::{context::Context, manifest::Manifest};
    ///
    /// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
    /// let context = Context::new(&manifest, ".gitlab-ci.yml");
    /// assert_eq!(
    ///     context.expand("cargo run --bin {binary}"),
    ///     "cargo run --bin rustmanifest"
    /// );
    /// ```
    #[must_use]
    pub fn expand(&self, text: &str) -> String {
        text.replace("{binary}", self.manifest.binary())
            .replace("{workflow}", self.workflow_path)
    }
}

#[cfg(test)]
mod tests {
    use super::Context;
    use crate::manifest::Manifest;

    #[test]
    fn both_placeholders_are_expanded() {
        let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
        let context = Context::new(&manifest, ".gitlab-ci.yml");
        assert_eq!(
            context.expand("{workflow} {binary}"),
            ".gitlab-ci.yml rustmanifest"
        );
    }
}
