// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Command-line surface of the CI generator.

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::catalog::Group;

/// Top-level arguments of the `rustmanifest-ci` binary.
///
/// # Example
///
/// ```no_run
/// use clap::Parser;
/// use rustmanifest_ci::Cli;
///
/// let cli = Cli::parse_from(["rustmanifest-ci", "list"]);
/// assert!(matches!(cli.command, rustmanifest_ci::Command::List(_)));
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "rustmanifest-ci",
    version,
    about = "Generate logical CI with one file per job"
)]
pub struct Cli {
    /// Repository root where CI files are read or written.
    #[arg(short, long, default_value = ".")]
    pub root: PathBuf,

    /// Selected subcommand.
    #[command(subcommand)]
    pub command: Command
}

/// Available subcommands of the generator.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create the main workflow file and one file per selected job.
    Init(InitArgs),
    /// Uncomment a job reference in the main workflow file.
    Enable(ToggleArgs),
    /// Comment out a job reference in the main workflow file.
    Disable(ToggleArgs),
    /// Print every catalog job with its current state.
    List(ListArgs),
    /// Print publishable workspace crates in dependency-first order.
    PublishOrder(PublishOrderArgs)
}

/// Arguments for `init`.
///
/// # Example
///
/// ```no_run
/// use clap::Parser;
/// use rustmanifest_ci::args::InitArgs;
///
/// let args = InitArgs::parse_from(["init", "--platform", "gitlab"]);
/// assert!(args.jobs.is_empty());
/// ```
#[derive(Debug, Parser)]
pub struct InitArgs {
    /// CI provider to generate files for.
    #[arg(short, long, value_enum)]
    pub platform: Platform,

    /// Comma-separated job identifiers; defaults to the whole catalog.
    #[arg(long, value_delimiter = ',')]
    pub jobs: Vec<String>,

    /// Comma-separated job groups; merged with --jobs when both are set.
    #[arg(long = "group", value_enum, value_delimiter = ',')]
    pub groups: Vec<Group>,

    /// Overwrite files that already exist.
    #[arg(long)]
    pub force: bool
}

/// Arguments for `enable` and `disable`.
#[derive(Debug, Parser)]
pub struct ToggleArgs {
    /// Job identifier to toggle.
    #[arg(short, long)]
    pub job: String,

    /// CI provider; detected from existing files when omitted.
    #[arg(short, long, value_enum)]
    pub platform: Option<Platform>
}

/// Arguments for `list`.
#[derive(Debug, Parser)]
pub struct ListArgs {
    /// CI provider; detected from existing files when omitted.
    #[arg(short, long, value_enum)]
    pub platform: Option<Platform>,

    /// Comma-separated job groups to display; defaults to every group.
    #[arg(long = "group", value_enum, value_delimiter = ',')]
    pub groups: Vec<Group>
}

/// Arguments for `publish-order`.
#[derive(Debug, Parser)]
pub struct PublishOrderArgs {}

/// Supported CI providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Platform {
    /// GitHub Actions: one workflow with reusable `_job.yml` files.
    Github,
    /// GitLab CI: one `.gitlab-ci.yml` including files from `.gitlab-ci/jobs`.
    Gitlab
}
