// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Command dispatch shared by the library and the binary.

use std::{
    io::{Write as _, stdout},
    path::{Path, PathBuf},
    process::ExitCode
};

use masterror::{AppResult, ResultExt as _};

use crate::{
    args::{Cli, Command, InitArgs, ListArgs, Platform, PublishOrderArgs, ToggleArgs},
    catalog::{self, Group},
    error::CiError,
    files, github, gitlab,
    manifest::Manifest,
    workspace
};

/// Exit code used for operational failures of the generator.
pub const EXIT_ERROR: u8 = 2;

/// Runs a parsed command and returns the process exit code.
///
/// # Errors
///
/// Returns an error for invalid job names, missing or unwritable CI files,
/// and IO failures while printing the report.
///
/// # Example
///
/// ```no_run
/// use clap::Parser;
/// use rustmanifest_ci::{Cli, run};
///
/// let cli = Cli::parse_from(["rustmanifest-ci", "list"]);
/// let _code = run(&cli)?;
/// # Ok::<(), masterror::AppError>(())
/// ```
pub fn run(cli: &Cli) -> AppResult<ExitCode> {
    let root = cli.root.as_path();
    match &cli.command {
        Command::Init(args) => run_init(root, args),
        Command::Enable(args) => run_toggle(root, args, true),
        Command::Disable(args) => run_toggle(root, args, false),
        Command::List(args) => run_list(root, args),
        Command::PublishOrder(args) => run_publish_order(root, args)
    }
}

fn run_init(root: &Path, args: &InitArgs) -> AppResult<ExitCode> {
    let jobs = selected_jobs(&args.jobs, &args.groups)?;
    for job in &jobs {
        if catalog::find(job).is_none() {
            return Err(CiError::UnknownJob {
                name: (*job).to_owned()
            }
            .into());
        }
    }
    let manifest = Manifest::load(root)?;
    let mut generated: Vec<(PathBuf, String)> = Vec::with_capacity(jobs.len() + 1);
    match args.platform {
        Platform::Github => {
            generated.push((github::main_path(), github::render_main(&jobs)?));
            for job in &jobs {
                generated.push((github::job_path(job)?, github::render_job(job, &manifest)?));
            }
        }
        Platform::Gitlab => {
            generated.push((gitlab::main_path(), gitlab::render_main(&jobs)?));
            for job in &jobs {
                generated.push((gitlab::job_path(job)?, gitlab::render_job(job, &manifest)?));
            }
        }
    }
    for (path, content) in &generated {
        files::write_new(&root.join(path), content, args.force)?;
    }
    let stdout = stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "platform: {}", platform_name(args.platform)).context("writing output")?;
    for (path, _) in &generated {
        writeln!(handle, "wrote {}", path.display()).context("writing output")?;
    }
    handle.flush().context("flushing stdout")?;
    Ok(ExitCode::SUCCESS)
}

fn selected_jobs(jobs: &[String], groups: &[Group]) -> AppResult<Vec<&'static str>> {
    if jobs.is_empty() && groups.is_empty() {
        return Ok(catalog::all_ids().collect());
    }
    let mut selected = Vec::new();
    for spec in catalog::JOBS {
        let by_job = jobs.iter().any(|job| job == spec.id);
        let by_group = groups.contains(&spec.group);
        if by_job || by_group {
            selected.push(spec.id);
        }
    }
    for job in jobs {
        if catalog::find(job).is_none() {
            return Err(CiError::UnknownJob {
                name: job.clone()
            }
            .into());
        }
    }
    Ok(selected)
}

fn run_toggle(root: &Path, args: &ToggleArgs, enable: bool) -> AppResult<ExitCode> {
    if catalog::find(&args.job).is_none() {
        return Err(CiError::UnknownJob {
            name: args.job.clone()
        }
        .into());
    }
    let platform = resolve_platform(root, args.platform)?;
    let path = root.join(main_path(platform));
    let text = files::read(&path)?;
    let marker = job_marker(platform, &args.job);
    let toggled = if is_block(platform) {
        files::toggle_block(&text, &marker, enable)
    } else {
        files::toggle_line(&text, &marker, enable)
    }
    .ok_or_else(|| CiError::MissingMarker {
        path: path.clone(),
        job:  args.job.clone()
    })?;
    files::write_existing(&path, &toggled)?;
    let stdout = stdout();
    let mut handle = stdout.lock();
    writeln!(
        handle,
        "{} job {} in {}",
        if enable { "enabled" } else { "disabled" },
        args.job,
        path.display()
    )
    .context("writing output")?;
    handle.flush().context("flushing stdout")?;
    Ok(ExitCode::SUCCESS)
}

fn run_list(root: &Path, args: &ListArgs) -> AppResult<ExitCode> {
    let platform = resolve_platform(root, args.platform)?;
    let path = root.join(main_path(platform));
    let text = files::read(&path)?;
    let stdout = stdout();
    let mut handle = stdout.lock();
    for spec in catalog::JOBS {
        if !args.groups.is_empty() && !args.groups.contains(&spec.group) {
            continue;
        }
        let state = match files::is_enabled(&text, &job_marker(platform, spec.id)) {
            Some(true) => "enabled",
            Some(false) => "disabled",
            None => "absent"
        };
        writeln!(handle, "{}\t{}\t{state}", spec.id, spec.group.as_str())
            .context("writing output")?;
    }
    handle.flush().context("flushing stdout")?;
    Ok(ExitCode::SUCCESS)
}

fn resolve_platform(root: &Path, explicit: Option<Platform>) -> AppResult<Platform> {
    if let Some(platform) = explicit {
        return Ok(platform);
    }
    if root.join(github::MAIN_FILE).is_file() {
        return Ok(Platform::Github);
    }
    if root.join(gitlab::MAIN_FILE).is_file() {
        return Ok(Platform::Gitlab);
    }
    Err(CiError::NoConfigFound {
        root: root.to_path_buf()
    }
    .into())
}

const fn main_path(platform: Platform) -> &'static str {
    match platform {
        Platform::Github => github::MAIN_FILE,
        Platform::Gitlab => gitlab::MAIN_FILE
    }
}

fn run_publish_order(root: &Path, _args: &PublishOrderArgs) -> AppResult<ExitCode> {
    let crates = workspace::discover(root)?;
    let order = workspace::publish_order(&crates)?;
    let stdout = stdout();
    let mut handle = stdout.lock();
    for (idx, krate) in order.iter().enumerate() {
        writeln!(
            handle,
            "{}\t{}\t{}",
            idx + 1,
            krate.name,
            krate.path.display()
        )
        .context("writing output")?;
    }
    for krate in &crates {
        if !krate.publish {
            writeln!(handle, "skip\t{}\t{}", krate.name, krate.path.display())
                .context("writing output")?;
        }
    }
    handle.flush().context("flushing stdout")?;
    Ok(ExitCode::SUCCESS)
}

fn job_marker(platform: Platform, job: &str) -> String {
    match platform {
        Platform::Github => github::marker(job),
        Platform::Gitlab => gitlab::marker(job)
    }
}

const fn is_block(platform: Platform) -> bool {
    match platform {
        Platform::Github => true,
        Platform::Gitlab => false
    }
}

const fn platform_name(platform: Platform) -> &'static str {
    match platform {
        Platform::Github => "github",
        Platform::Gitlab => "gitlab"
    }
}

#[cfg(test)]
mod tests {
    use super::{Platform, is_block, job_marker, main_path, platform_name, resolve_platform};

    #[test]
    fn platform_helpers_cover_both_providers() {
        assert_eq!(main_path(Platform::Github), ".github/workflows/ci.yml");
        assert_eq!(main_path(Platform::Gitlab), ".gitlab-ci.yml");
        assert!(is_block(Platform::Github));
        assert!(!is_block(Platform::Gitlab));
        assert_eq!(platform_name(Platform::Gitlab), "gitlab");
        assert!(job_marker(Platform::Github, "fmt").contains("fmt:"));
    }

    #[test]
    fn detection_requires_an_existing_main_file() {
        let dir = tempfile::tempdir().unwrap();
        assert!(resolve_platform(dir.path(), None).is_err());
        assert_eq!(
            resolve_platform(dir.path(), Some(Platform::Gitlab)).unwrap(),
            Platform::Gitlab
        );
    }

    #[test]
    fn selected_jobs_supports_jobs_and_groups() {
        use crate::catalog::Group;

        let all = super::selected_jobs(&[], &[]).unwrap();
        assert_eq!(all.len(), crate::catalog::JOBS.len());
        let security = super::selected_jobs(&[], &[Group::Security]).unwrap();
        assert_eq!(security, vec!["audit", "deny"]);
        let merged = super::selected_jobs(&["fmt".to_owned()], &[Group::Security]).unwrap();
        assert_eq!(merged, vec!["fmt", "audit", "deny"]);
        assert!(super::selected_jobs(&["nope".to_owned()], &[]).is_err());
    }
}
