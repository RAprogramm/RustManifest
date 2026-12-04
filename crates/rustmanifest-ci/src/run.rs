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
    args::{Cli, Command, InitArgs, ListArgs, Platform, ToggleArgs},
    catalog,
    error::CiError,
    files, github, gitlab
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
        Command::List(args) => run_list(root, args)
    }
}

fn run_init(root: &Path, args: &InitArgs) -> AppResult<ExitCode> {
    let jobs: Vec<&str> = if args.jobs.is_empty() {
        catalog::all_ids().collect()
    } else {
        args.jobs.iter().map(String::as_str).collect()
    };
    for job in &jobs {
        if catalog::find(job).is_none() {
            return Err(CiError::UnknownJob {
                name: (*job).to_owned()
            }
            .into());
        }
    }
    let mut generated: Vec<(PathBuf, String)> = Vec::with_capacity(jobs.len() + 1);
    match args.platform {
        Platform::Github => {
            generated.push((github::main_path(), github::render_main(&jobs)?));
            for job in &jobs {
                generated.push((github::job_path(job)?, github::render_job(job)?));
            }
        }
        Platform::Gitlab => {
            generated.push((gitlab::main_path(), gitlab::render_main(&jobs)?));
            for job in &jobs {
                generated.push((gitlab::job_path(job)?, gitlab::render_job(job)?));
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
    for job in catalog::all_ids() {
        let state = match files::is_enabled(&text, &job_marker(platform, job)) {
            Some(true) => "enabled",
            Some(false) => "disabled",
            None => "absent"
        };
        writeln!(handle, "{job}\t{state}").context("writing output")?;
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
}
