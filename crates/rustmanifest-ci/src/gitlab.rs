// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! GitLab CI renderer: one pipeline file including one file per job.

use std::{fmt::Write as _, path::PathBuf};

use masterror::{AppResult, ResultExt as _};

use crate::{
    catalog, context::Context, error::CiError, header::GENERATED_HEADER, manifest::Manifest,
    render
};

/// Directory holding generated GitLab CI job files.
pub const JOB_DIR: &str = ".gitlab-ci/jobs";

/// Path of the generated main pipeline file.
pub const MAIN_FILE: &str = ".gitlab-ci.yml";

/// Returns the path of the included job file.
///
/// # Errors
///
/// Returns an error when the job is not part of the catalog.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::gitlab::job_path;
///
/// assert_eq!(
///     job_path("fmt").unwrap().to_str(),
///     Some(".gitlab-ci/jobs/fmt.yml")
/// );
/// assert!(job_path("unknown").is_err());
/// ```
pub fn job_path(job: &str) -> AppResult<PathBuf> {
    catalog::find(job)
        .map(|spec| PathBuf::from(format!("{JOB_DIR}/{}.yml", spec.id)))
        .ok_or_else(|| {
            CiError::UnknownJob {
                name: job.to_owned()
            }
            .into()
        })
}

/// Returns the path of the generated main pipeline file.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::gitlab::main_path;
///
/// assert_eq!(main_path().to_str(), Some(".gitlab-ci.yml"));
/// ```
#[must_use]
pub fn main_path() -> PathBuf {
    PathBuf::from(MAIN_FILE)
}

/// Returns the line that identifies a job include in the main file.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::gitlab::marker;
///
/// assert_eq!(marker("fmt"), "- local: '.gitlab-ci/jobs/fmt.yml'");
/// ```
#[must_use]
pub fn marker(job: &str) -> String {
    format!("- local: '{JOB_DIR}/{job}.yml'")
}

/// Renders the main pipeline for the given job identifiers.
///
/// # Errors
///
/// Returns an error when a job is unknown or the text cannot be assembled.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::gitlab::render_main;
///
/// let text = render_main(&["fmt"]).unwrap();
/// assert!(text.contains("- local: '.gitlab-ci/jobs/fmt.yml'"));
/// assert!(render_main(&["missing"]).is_err());
/// ```
pub fn render_main(jobs: &[&str]) -> AppResult<String> {
    let mut out = String::with_capacity(1024);
    out.push_str(GENERATED_HEADER);
    out.push_str("\ninclude:\n");
    let mut stages: Vec<&str> = Vec::new();
    for job in jobs {
        let spec = catalog::find(job).ok_or_else(|| CiError::UnknownJob {
            name: (*job).to_owned()
        })?;
        writeln!(out, "  {}", marker(spec.id)).context("building main pipeline")?;
        if !stages.contains(&spec.stage) {
            stages.push(spec.stage);
        }
    }
    out.push_str("\nstages:\n");
    for stage in stages {
        writeln!(out, "  - {stage}").context("building main pipeline")?;
    }
    Ok(out)
}

/// Renders the included job file for one job.
///
/// # Errors
///
/// Returns an error when the job is not part of the catalog.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::{gitlab::render_job, manifest::Manifest};
///
/// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
/// assert!(
///     render_job("test", &manifest)
///         .unwrap()
///         .contains("stage: test")
/// );
/// assert!(render_job("missing", &manifest).is_err());
/// ```
pub fn render_job(job: &str, manifest: &Manifest) -> AppResult<String> {
    let spec = catalog::find(job).ok_or_else(|| CiError::UnknownJob {
        name: job.to_owned()
    })?;
    let mut out = String::with_capacity(1024);
    out.push_str(GENERATED_HEADER);
    out.push('\n');
    let context = Context::new(manifest, MAIN_FILE);
    out.push_str(&render::gitlab_body(spec, &context)?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{job_path, marker, render_job, render_main};
    use crate::manifest::Manifest;

    fn manifest() -> Manifest {
        Manifest::parse("[package]\nname = \"demo\"\n").unwrap()
    }

    #[test]
    fn main_pipeline_includes_each_job_once() {
        let text = render_main(&["fmt", "clippy", "test"]).unwrap();
        assert_eq!(text.matches("- local:").count(), 3);
        assert!(text.contains("stages:\n  - check\n  - test\n"));
    }

    #[test]
    fn job_file_has_a_stage_and_a_script() {
        let text = render_job("test", &manifest()).unwrap();
        assert!(text.contains("stage: test"));
        assert!(text.contains("cargo nextest run"));
        assert!(text.contains("cargo test --doc"));
    }

    #[test]
    fn unknown_jobs_are_rejected() {
        assert!(render_main(&["nope"]).is_err());
        assert!(render_job("nope", &manifest()).is_err());
        assert!(job_path("nope").is_err());
        assert_eq!(marker("fmt"), "- local: '.gitlab-ci/jobs/fmt.yml'");
    }
}
