// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! GitHub Actions renderer: one small workflow plus reusable job workflows.

use std::{fmt::Write as _, path::PathBuf};

use masterror::{AppResult, ResultExt as _};

use crate::{
    catalog, context::Context, error::CiError, header::GENERATED_HEADER, manifest::Manifest,
    render
};

/// Directory holding generated GitHub Actions workflows.
pub const JOB_DIR: &str = ".github/workflows";

/// Path of the generated main workflow.
pub const MAIN_FILE: &str = ".github/workflows/ci.yml";

/// Returns the path of the reusable workflow for a job.
///
/// # Errors
///
/// Returns an error when the job is not part of the catalog.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::github::job_path;
///
/// assert_eq!(
///     job_path("fmt").unwrap().to_str(),
///     Some(".github/workflows/_fmt.yml")
/// );
/// assert!(job_path("unknown").is_err());
/// ```
pub fn job_path(job: &str) -> AppResult<PathBuf> {
    catalog::find(job)
        .map(|spec| PathBuf::from(format!("{JOB_DIR}/_{}.yml", spec.id)))
        .ok_or_else(|| {
            CiError::UnknownJob {
                name: job.to_owned()
            }
            .into()
        })
}

/// Returns the path of the generated main workflow.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::github::main_path;
///
/// assert_eq!(main_path().to_str(), Some(".github/workflows/ci.yml"));
/// ```
#[must_use]
pub fn main_path() -> PathBuf {
    PathBuf::from(MAIN_FILE)
}

/// Returns the line that identifies a job reference in the main workflow.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::github::marker;
///
/// assert_eq!(marker("fmt"), "  fmt:");
/// ```
#[must_use]
pub fn marker(job: &str) -> String {
    format!("  {job}:")
}

/// Renders the main workflow for the given job identifiers.
///
/// # Errors
///
/// Returns an error when a job is unknown or the text cannot be assembled.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::github::render_main;
///
/// let text = render_main(&["fmt"]).unwrap();
/// assert!(text.contains("uses: ./.github/workflows/_fmt.yml"));
/// assert!(render_main(&["missing"]).is_err());
/// ```
pub fn render_main(jobs: &[&str]) -> AppResult<String> {
    let mut out = String::with_capacity(2048);
    out.push_str(GENERATED_HEADER);
    out.push_str(
        r"
name: CI

on:
  push:
    branches: [main]
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}

env:
  CARGO_TERM_COLOR: always
  CARGO_INCREMENTAL: 0

jobs:
"
    );
    for job in jobs {
        let spec = catalog::find(job).ok_or_else(|| CiError::UnknownJob {
            name: (*job).to_owned()
        })?;
        writeln!(out, "  {}:", spec.id).context("building main workflow")?;
        writeln!(out, "    uses: ./.github/workflows/_{}.yml", spec.id)
            .context("building main workflow")?;
    }
    Ok(out)
}

/// Renders the reusable workflow file for one job.
///
/// # Errors
///
/// Returns an error when the job is not part of the catalog.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::{github::render_job, manifest::Manifest};
///
/// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
/// assert!(
///     render_job("fmt", &manifest)
///         .unwrap()
///         .contains("workflow_call:")
/// );
/// assert!(render_job("missing", &manifest).is_err());
/// ```
pub fn render_job(job: &str, manifest: &Manifest) -> AppResult<String> {
    let spec = catalog::find(job).ok_or_else(|| CiError::UnknownJob {
        name: job.to_owned()
    })?;
    let mut out = String::with_capacity(2048);
    out.push_str(GENERATED_HEADER);
    write!(
        out,
        "\nname: {}\n\non:\n  workflow_call:\n\njobs:\n  {}:\n    name: {}\n",
        spec.title, spec.id, spec.title
    )
    .context("building job workflow")?;
    if spec.matrix {
        out.push_str("    runs-on: ${{ matrix.os }}\n");
        out.push_str("    strategy:\n      fail-fast: false\n      matrix:\n");
        out.push_str("        os: [ubuntu-latest, macos-latest, windows-latest]\n");
    } else {
        out.push_str("    runs-on: ubuntu-latest\n");
    }
    out.push_str("    steps:\n");
    let context = Context::new(manifest, JOB_DIR);
    out.push_str(&render::github_steps(spec, &context)?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{job_path, marker, render_job, render_main};

    #[test]
    fn main_workflow_stays_small_and_has_no_dependencies() {
        let text = render_main(&["fmt", "test"]).unwrap();
        assert!(text.contains("pull_request:"));
        assert!(text.contains("uses: ./.github/workflows/_fmt.yml"));
        assert!(!text.contains("needs:"));
        assert!(text.lines().count() < 40);
    }

    fn manifest() -> crate::manifest::Manifest {
        crate::manifest::Manifest::parse("[package]\nname = \"demo\"\n").unwrap()
    }

    #[test]
    fn job_workflow_is_reusable_and_pins_actions() {
        let text = render_job("clippy", &manifest()).unwrap();
        assert!(text.contains("workflow_call:"));
        assert!(text.contains("cargo clippy"));
        assert!(text.contains("actions/checkout@3d3c42e5"));
        assert!(text.contains(" # v"));
    }

    #[test]
    fn nightly_and_matrix_jobs_are_rendered() {
        let fmt = render_job("fmt", &manifest()).unwrap();
        assert!(fmt.contains("rustup toolchain install nightly"));
        assert!(fmt.contains("rustup component add rustfmt --toolchain nightly"));
        let test = render_job("test", &manifest()).unwrap();
        assert!(test.contains("runs-on: ${{ matrix.os }}"));
        assert!(test.contains("windows-latest"));
    }

    #[test]
    fn unknown_jobs_are_rejected() {
        assert!(render_main(&["nope"]).is_err());
        assert!(render_job("nope", &manifest()).is_err());
        assert!(job_path("nope").is_err());
        assert_eq!(marker("fmt"), "  fmt:");
    }
}
