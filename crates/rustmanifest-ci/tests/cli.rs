// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Integration tests for the `rustmanifest-ci` binary.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code is allowed to fail loudly on broken invariants"
)]

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn tool() -> Command {
    Command::cargo_bin("rustmanifest-ci").unwrap()
}

fn in_dir(dir: &TempDir) -> Command {
    let mut cmd = tool();
    cmd.arg("--root").arg(dir.path());
    cmd
}

#[test]
fn init_github_creates_main_and_job_files() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "fmt,clippy"])
        .assert()
        .success()
        .stdout(predicate::str::contains("wrote .github/workflows/ci.yml"));
    let main = fs::read_to_string(dir.path().join(".github/workflows/ci.yml")).unwrap();
    assert!(main.contains("uses: ./.github/workflows/_fmt.yml"));
    assert!(main.contains("uses: ./.github/workflows/_clippy.yml"));
    assert!(!main.contains("test:"));
    let job = fs::read_to_string(dir.path().join(".github/workflows/_fmt.yml")).unwrap();
    assert!(job.contains("workflow_call:"));
    assert!(job.contains("SPDX-License-Identifier"));
}

#[test]
fn init_gitlab_creates_include_and_job_files() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "gitlab", "--jobs", "fmt,test"])
        .assert()
        .success();
    let main = fs::read_to_string(dir.path().join(".gitlab-ci.yml")).unwrap();
    assert!(main.contains("- local: '.gitlab-ci/jobs/fmt.yml'"));
    assert!(main.contains("stages:\n  - check\n  - test\n"));
    let job = fs::read_to_string(dir.path().join(".gitlab-ci/jobs/test.yml")).unwrap();
    assert!(job.contains("stage: test"));
}

#[test]
fn github_job_can_be_disabled_and_enabled() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "fmt,coverage"])
        .assert()
        .success();
    in_dir(&dir)
        .args(["disable", "--job", "coverage"])
        .assert()
        .success()
        .stdout(predicate::str::contains("disabled job coverage"));
    let path = dir.path().join(".github/workflows/ci.yml");
    let off = fs::read_to_string(&path).unwrap();
    assert!(off.contains("#   coverage:\n#     uses: ./.github/workflows/_coverage.yml\n"));
    assert!(!off.contains("\n  coverage:"));
    in_dir(&dir)
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("coverage\tcode\tdisabled"));
    in_dir(&dir)
        .args(["enable", "--job", "coverage"])
        .assert()
        .success();
    let on = fs::read_to_string(&path).unwrap();
    assert!(!on.contains("#   coverage:"));
    assert!(on.contains("  coverage:\n    uses: ./.github/workflows/_coverage.yml\n"));
}

#[test]
fn gitlab_job_can_be_disabled_without_changing_its_file() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "gitlab", "--jobs", "fmt,deny"])
        .assert()
        .success();
    in_dir(&dir)
        .args(["disable", "--job", "deny"])
        .assert()
        .success();
    let main = fs::read_to_string(dir.path().join(".gitlab-ci.yml")).unwrap();
    assert!(main.contains("#   - local: '.gitlab-ci/jobs/deny.yml'"));
    let job = fs::read_to_string(dir.path().join(".gitlab-ci/jobs/deny.yml")).unwrap();
    assert!(job.contains("\ndeny:\n  stage: check\n"));
    assert!(job.contains("cargo deny check"));
}

#[test]
fn gitlab_job_can_be_enabled_with_explicit_platform() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "gitlab", "--jobs", "fmt,deny"])
        .assert()
        .success();
    in_dir(&dir)
        .args(["disable", "--job", "deny", "--platform", "gitlab"])
        .assert()
        .success();
    in_dir(&dir)
        .args(["list", "--platform", "gitlab"])
        .assert()
        .success()
        .stdout(predicate::str::contains("deny\tsecurity\tdisabled"));
    in_dir(&dir)
        .args(["enable", "--job", "deny", "--platform", "gitlab"])
        .assert()
        .success();
    let main = fs::read_to_string(dir.path().join(".gitlab-ci.yml")).unwrap();
    assert!(!main.contains("#   - local: '.gitlab-ci/jobs/deny.yml'"));
}

#[test]
fn init_refuses_to_overwrite_and_force_allows_it() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "fmt"])
        .assert()
        .success();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "fmt"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("already exists"));
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "fmt", "--force"])
        .assert()
        .success();
}

#[test]
fn init_without_jobs_generates_the_whole_catalog() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github"])
        .assert()
        .success();
    let main = fs::read_to_string(dir.path().join(".github/workflows/ci.yml")).unwrap();
    assert_eq!(main.matches("    uses: ").count(), 13);
    assert_eq!(
        fs::read_dir(dir.path().join(".github/workflows"))
            .unwrap()
            .count(),
        14
    );
}

#[test]
fn disabling_an_absent_job_reports_missing_marker() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "fmt"])
        .assert()
        .success();
    in_dir(&dir)
        .args(["disable", "--job", "clippy"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("no reference"));
}

#[test]
fn unknown_job_and_missing_config_are_rejected() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--jobs", "nope"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("unknown job"));
    in_dir(&dir)
        .arg("list")
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("run init first"));
    in_dir(&dir)
        .args(["disable", "--job", "nope"])
        .assert()
        .failure()
        .code(2);
}

#[test]
fn init_and_list_can_filter_by_group() {
    let dir = TempDir::new().unwrap();
    in_dir(&dir)
        .arg("init")
        .args(["--platform", "github", "--group", "security"])
        .assert()
        .success();
    let main = fs::read_to_string(dir.path().join(".github/workflows/ci.yml")).unwrap();
    assert!(main.contains("_audit.yml"));
    assert!(main.contains("_deny.yml"));
    assert!(!main.contains("_fmt.yml"));
    in_dir(&dir)
        .args(["list", "--group", "security"])
        .assert()
        .success()
        .stdout(predicate::str::contains("audit\tsecurity\tenabled"))
        .stdout(predicate::str::contains("deny\tsecurity\tenabled"))
        .stdout(predicate::str::contains("fmt\tcode").not());
}
