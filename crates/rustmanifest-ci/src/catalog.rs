// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Single source of truth for generated checks and their commands.

use clap::ValueEnum;

/// Rust toolchain used by a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toolchain {
    /// The current stable toolchain.
    Stable,
    /// The nightly toolchain.
    Nightly,
    /// The version declared as `rust-version` in `Cargo.toml`.
    Msrv
}

impl Toolchain {
    /// Returns the toolchain name; `Msrv` resolves through the manifest.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::catalog::Toolchain;
    ///
    /// assert_eq!(Toolchain::Stable.as_str(), "stable");
    /// assert_eq!(Toolchain::Nightly.as_str(), "nightly");
    /// assert_eq!(Toolchain::Msrv.as_str(), "msrv");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Nightly => "nightly",
            Self::Msrv => "msrv"
        }
    }
}

/// Logical group used for filtering jobs in the CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Group {
    /// Code quality and correctness checks.
    Code,
    /// Security and supply-chain checks.
    Security,
    /// Repository and CI infrastructure checks.
    Infra
}

impl Group {
    /// Returns the stable CLI/display name of the group.
    ///
    /// # Example
    ///
    /// ```
    /// use rustmanifest_ci::catalog::Group;
    ///
    /// assert_eq!(Group::Code.as_str(), "code");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Security => "security",
            Self::Infra => "infra"
        }
    }
}

/// One command with its arguments and optional environment variables.
#[derive(Debug)]
pub struct CommandSpec {
    /// Executable or script path.
    pub program:     &'static str,
    /// Arguments passed to the executable, in order.
    pub args:        &'static [&'static str],
    /// Environment variables set for this command only.
    pub env:         &'static [(&'static str, &'static str)],
    /// Skip this command when generating GitLab CI.
    pub github_only: bool
}

/// Declarative definition of one CI check.
#[derive(Debug)]
pub struct JobSpec {
    /// Short identifier used on the command line and in file names.
    pub id:              &'static str,
    /// Human-readable job title.
    pub title:           &'static str,
    /// Logical group used for CLI filtering.
    pub group:           Group,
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
        env: &[],
        github_only: false
    }
}

const fn tool(program: &'static str, args: &'static [&'static str]) -> CommandSpec {
    CommandSpec {
        program,
        args,
        env: &[],
        github_only: false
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
        group:           Group::Code,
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
        group:           Group::Code,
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
        group:           Group::Code,
        stage:           "test",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &["cargo-nextest"],
        commands:        &[
            cargo(&["nextest", "run", "--all-features"]),
            cargo(&["test", "--doc", "--all-features"])
        ],
        audit_action:    false,
        upload_coverage: false,
        matrix:          true
    },
    JobSpec {
        id:              "coverage",
        title:           "Coverage",
        group:           Group::Code,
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
        group:           Group::Security,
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
        group:           Group::Security,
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
        id:              "reuse",
        title:           "Licensing",
        group:           Group::Infra,
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &["uv"],
        commands:        &[tool("uvx", &["reuse", "lint"])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "lint-config",
        title:           "Lint CI Configuration",
        group:           Group::Infra,
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &["uv", "zizmor"],
        commands:        &[
            CommandSpec {
                program:     "zizmor",
                args:        &["{workflow}"],
                env:         &[],
                github_only: true
            },
            tool("uvx", &["yamllint", "{workflow}"])
        ],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "release-build",
        title:           "Release Build",
        group:           Group::Infra,
        stage:           "build",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[cargo(&["build", "--release", "--all-features"])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "self-analysis",
        title:           "Self Analysis",
        group:           Group::Infra,
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[cargo(&[
            "run", "--bin", "{binary}", "--", "check", "crates", "--format", "json"
        ])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "versions",
        title:           "Versions",
        group:           Group::Infra,
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[cargo(&["run", "--bin", "{binary}", "--", "versions", "."])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "msrv",
        title:           "MSRV",
        group:           Group::Code,
        stage:           "check",
        toolchain:       Toolchain::Msrv,
        components:      &[],
        install_tools:   &[],
        commands:        &[cargo(&["check", "--workspace", "--all-features"])],
        audit_action:    false,
        upload_coverage: false,
        matrix:          false
    },
    JobSpec {
        id:              "docs",
        title:           "Documentation",
        group:           Group::Code,
        stage:           "check",
        toolchain:       Toolchain::Stable,
        components:      &[],
        install_tools:   &[],
        commands:        &[CommandSpec {
            program:     "cargo",
            args:        &["doc", "--workspace", "--all-features", "--no-deps"],
            env:         &[("RUSTDOCFLAGS", "-D warnings")],
            github_only: false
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
    use super::{JOBS, Toolchain, all_ids, find};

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
    fn msrv_job_reads_toolchain_from_manifest() {
        assert_eq!(find("msrv").map(|job| job.toolchain), Some(Toolchain::Msrv));
    }

    #[test]
    fn unknown_job_is_not_found() {
        assert!(find("nonexistent").is_none());
        assert!(all_ids().all(|id| find(id).is_some()));
    }

    #[test]
    fn toolchain_as_str_covers_every_variant() {
        assert_eq!(Toolchain::Stable.as_str(), "stable");
        assert_eq!(Toolchain::Nightly.as_str(), "nightly");
        assert_eq!(Toolchain::Msrv.as_str(), "msrv");
    }

    #[test]
    fn cargo_helper_produces_a_cargo_command() {
        let command = super::cargo(&["test"]);
        assert_eq!(command.program, "cargo");
        assert_eq!(command.args, &["test"]);
        assert_eq!(command.env, []);
        assert!(!command.github_only);
    }

    #[test]
    fn tool_helper_produces_a_command() {
        let command = super::tool("uvx", &["reuse", "lint"]);
        assert_eq!(command.program, "uvx");
        assert_eq!(command.args, &["reuse", "lint"]);
        assert_eq!(command.env, []);
        assert!(!command.github_only);
    }
}
