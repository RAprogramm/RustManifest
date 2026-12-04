// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Single source of truth for generated checks and their commands.

/// Rust toolchain used by a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toolchain {
    /// The current stable toolchain.
    Stable,
    /// The nightly toolchain.
    Nightly
}

impl Toolchain {
    /// Returns the name accepted by `rustup`.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::catalog::Toolchain;
    ///
    /// assert_eq!(Toolchain::Stable.as_str(), "stable");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Nightly => "nightly"
        }
    }
}

/// One command with its arguments and optional environment variables.
#[derive(Debug)]
pub struct CommandSpec {
    /// Executable or script path.
    pub program: &'static str,
    /// Arguments passed to the executable, in order.
    pub args:    &'static [&'static str],
    /// Environment variables set for this command only.
    pub env:     &'static [(&'static str, &'static str)]
}

/// Declarative definition of one CI check.
#[derive(Debug)]
pub struct JobSpec {
    /// Short identifier used on the command line and in file names.
    pub id:              &'static str,
    /// Human-readable job title.
    pub title:           &'static str,
    /// Stage used by GitLab CI.
    pub stage:           &'static str,
    /// Toolchain installed before the check runs.
    pub toolchain:       Toolchain,
    /// `rustup` components required by the commands.
    pub components:      &'static [&'static str],
    /// Cargo tools installed before the check runs.
    pub install_tools:   &'static [&'static str],
    /// Commands executed by the check.
    pub commands:        &'static [CommandSpec],
    /// Replaces the commands with the audited action on GitHub.
    pub audit_action:    bool,
    /// Uploads `lcov.info` to Codecov after the commands.
    pub upload_coverage: bool,
    /// Runs the job on every supported operating system.
    pub matrix:          bool
}

const fn cargo(args: &'static [&'static str]) -> CommandSpec {
    CommandSpec {
        program: "cargo",
        args,
        env: &[]
    }
}

/// All catalog checks in their default order.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::catalog::JOBS;
///
/// assert!(JOBS.iter().any(|job| job.id == "fmt"));
/// ```
pub static JOBS: &[JobSpec] = &[
    JobSpec {
        id:              "fmt",
        title:           "Format",
        stage:           "check",
        toolchain:       Toolchain::Nightly,
        components:      &["rustfmt"],
        install_tools:   &[],
        commands:        &[cargo(&["+nightly", "fmt", "--all", "--", "--check"])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "clippy",
        title:           "Clippy",
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &["clippy"],
        install_tools:   &[],
        commands:        &[cargo(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
            "-W",
            "clippy::pedantic",
            "-W",
            "clippy::nursery"
        ])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "test",
        title:           "Tests",
        stage:           "test",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[cargo(&["test", "--workspace", "--all-features"])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          true
    },
    JobSpec {
        id:              "coverage",
        title:           "Coverage",
        stage:           "test",
        toolchain:       Toolchain::Stable,
        components:      &["llvm-tools-preview"],
        install_tools:   &["cargo-llvm-cov", "cargo-nextest"],
        commands:        &[cargo(&[
            "llvm-cov",
            "nextest",
            "--all-features",
            "--lcov",
            "--output-path",
            "lcov.info"
        ])],
        audit_action:    false,
        upload_coverage: true,
        matrix:          false
    },
    JobSpec {
        id:              "audit",
        title:           "Security Audit",
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &["cargo-audit"],
        commands:        &[cargo(&["audit"])],
        audit_action:    true,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "deny",
        title:           "Dependency Policy",
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &["cargo-deny"],
        commands:        &[cargo(&["deny", "check"])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "versions",
        title:           "Versions",
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[
            cargo(&["build", "-p", "rustmanifest-cli"]),
            CommandSpec {
                program: "./target/debug/rustmanifest",
                args:    &["versions", "."],
                env:     &[]
            }
        ],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "docs",
        title:           "Documentation",
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[CommandSpec {
            program: "cargo",
            args:    &["doc", "--workspace", "--all-features", "--no-deps"],
            env:     &[("RUSTDOCFLAGS", "-D warnings")]
        }],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    }
];

/// Returns the check with the given identifier.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::catalog::find;
///
/// assert_eq!(find("fmt").map(|job| job.title), Some("Format"));
/// assert!(find("missing").is_none());
/// ```
#[must_use]
pub fn find(id: &str) -> Option<&'static JobSpec> {
    JOBS.iter().find(|job| job.id == id)
}

/// Returns every catalog identifier in default order.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::catalog::all_ids;
///
/// assert!(all_ids().any(|id| id == "test"));
/// ```
pub fn all_ids() -> impl Iterator<Item = &'static str> {
    JOBS.iter().map(|job| job.id)
}

#[cfg(test)]
mod tests {
    use super::{JOBS, all_ids, find};

    #[test]
    fn every_job_has_distinct_id_and_a_command() {
        let mut ids = Vec::new();
        for job in JOBS {
            assert_ne!(job.id, "");
            assert_ne!(job.title, "");
            assert!(!job.commands.is_empty() || job.audit_action);
            ids.push(job.id);
        }
        ids.sort_unstable();
        let unique = {
            let mut copy = ids.clone();
            copy.dedup();
            copy
        };
        assert_eq!(ids, unique);
    }

    #[test]
    fn unknown_job_is_not_found() {
        assert!(find("nonexistent").is_none());
        assert!(all_ids().all(|id| find(id).is_some()));
    }

    #[test]
    fn cargo_helper_produces_a_cargo_command() {
        let command = super::cargo(&["test"]);
        assert_eq!(command.program, "cargo");
        assert_eq!(command.args, &["test"]);
        assert_eq!(command.env, []);
    }
}
