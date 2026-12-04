// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Shared YAML builders used by both provider renderers.

use masterror::AppResult;

use crate::{
    actions::{AUDIT, CHECKOUT, CODECOV, INSTALL, RUST_CACHE},
    catalog::{CommandSpec, JobSpec, Toolchain}
};

/// Returns one shell command built from a program and its arguments.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::{catalog::CommandSpec, render::command_line};
///
/// let command = CommandSpec {
///     program: "cargo",
///     args:    &["test", "--workspace"],
///     env:     &[]
/// };
/// assert_eq!(command_line(&command), "cargo test --workspace");
/// ```
#[must_use]
pub fn command_line(command: &CommandSpec) -> String {
    let mut words = Vec::with_capacity(command.args.len() + 1);
    words.push(command.program);
    words.extend_from_slice(command.args);
    words.join(" ")
}

/// Returns the `steps` block of a GitHub reusable workflow.
///
/// # Errors
///
/// Returns an error when the YAML text cannot be assembled.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::{catalog::find, render::github_steps};
///
/// let steps = github_steps(find("test").unwrap()).unwrap();
/// assert!(steps.contains("rustup toolchain install stable"));
/// assert!(steps.contains("cargo test --workspace --all-features"));
/// ```
pub fn github_steps(spec: &JobSpec) -> AppResult<String> {
    let mut out = String::new();
    push_uses(&mut out, CHECKOUT, &[("persist-credentials", "false")]);
    let toolchain = spec.toolchain.as_str();
    let mut setup: Vec<String> = Vec::with_capacity(spec.components.len() + 2);
    setup.push(concat_lines(&[
        "rustup toolchain install ",
        toolchain,
        " --profile minimal"
    ]));
    for component in spec.components {
        setup.push(concat_lines(&[
            "rustup component add ",
            component,
            " --toolchain ",
            toolchain
        ]));
    }
    setup.push(concat_lines(&["rustup default ", toolchain]));
    push_run_block(&mut out, "Install Rust", &setup);
    push_uses(&mut out, RUST_CACHE, &[]);
    if !spec.install_tools.is_empty() && !spec.audit_action {
        let tools = spec.install_tools.join(",");
        push_uses(&mut out, INSTALL, &[("tool", &tools)]);
    }
    if spec.audit_action {
        push_uses(&mut out, AUDIT, &[]);
    } else {
        for command in spec.commands {
            push_run(&mut out, &command_line(command), command.env);
        }
    }
    if spec.upload_coverage {
        push_uses(
            &mut out,
            CODECOV,
            &[("files", "lcov.info"), ("fail_ci_if_error", "true")]
        );
    }
    Ok(out)
}

/// Returns the body of a GitLab CI job file.
///
/// # Errors
///
/// Returns an error when the YAML text cannot be assembled.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::{catalog::find, render::gitlab_body};
///
/// let body = gitlab_body(find("docs").unwrap()).unwrap();
/// assert!(body.contains("RUSTDOCFLAGS: -D warnings"));
/// assert!(body.contains("cargo doc --workspace"));
/// ```
pub fn gitlab_body(spec: &JobSpec) -> AppResult<String> {
    let mut out = String::new();
    push_line(&mut out, &[spec.id, ":"]);
    push_line(&mut out, &["  stage: ", spec.stage]);
    push_line(&mut out, &["  image: ", gitlab_image(spec.toolchain)]);
    let mut variables: Vec<(&str, &str)> = Vec::new();
    for command in spec.commands {
        for (key, value) in command.env {
            if !variables.iter().any(|(name, _)| name == key) {
                variables.push((key, value));
            }
        }
    }
    if !variables.is_empty() {
        push_line(&mut out, &["  variables:"]);
        for (key, value) in variables {
            push_line(&mut out, &["    ", key, ": ", value]);
        }
    }
    push_line(&mut out, &["  script:"]);
    if !spec.install_tools.is_empty() {
        let tools = spec.install_tools.join(" ");
        push_line(&mut out, &["    - cargo install ", &tools, " --locked"]);
    }
    for command in spec.commands {
        let command = command_line(command);
        push_line(&mut out, &["    - ", &command]);
    }
    if spec.upload_coverage {
        out.push_str("  artifacts:\n    paths:\n");
        push_line(&mut out, &["      - lcov.info"]);
    }
    Ok(out)
}

const fn gitlab_image(toolchain: Toolchain) -> &'static str {
    match toolchain {
        Toolchain::Stable => "rust:stable",
        Toolchain::Nightly => "rustlang/rust:nightly"
    }
}

fn concat_lines(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        out.push_str(part);
    }
    out
}

fn push_line(out: &mut String, parts: &[&str]) {
    out.push_str(&concat_lines(parts));
    out.push('\n');
}

fn push_uses(out: &mut String, reference: &str, with: &[(&str, &str)]) {
    push_line(out, &["      - uses: ", reference]);
    if !with.is_empty() {
        push_line(out, &["        with:"]);
        for (key, value) in with {
            push_line(out, &["          ", key, ": ", value]);
        }
    }
}

fn push_run_block(out: &mut String, name: &str, lines: &[String]) {
    push_line(out, &["      - name: ", name]);
    push_line(out, &["        run: |"]);
    for line in lines {
        push_line(out, &["          ", line]);
    }
}

fn push_run(out: &mut String, command: &str, env: &[(&str, &str)]) {
    if env.is_empty() {
        push_line(out, &["      - run: ", command]);
    } else {
        push_line(out, &["      - env:"]);
        for (key, value) in env {
            push_line(out, &["          ", key, ": ", value]);
        }
        push_line(out, &["        run: ", command]);
    }
}

#[cfg(test)]
mod tests {
    use super::{github_steps, gitlab_body};
    use crate::catalog::find;

    #[test]
    fn heavy_job_uses_shared_steps() {
        let steps = github_steps(find("coverage").unwrap()).unwrap();
        assert_eq!(steps.matches("      - uses: actions/checkout@").count(), 1);
        assert!(steps.contains("Swatinem/rust-cache@"));
        assert!(steps.contains("tool: cargo-llvm-cov,cargo-nextest"));
        assert!(steps.contains("codecov/codecov-action@"));
    }

    #[test]
    fn audit_job_replaces_commands_with_action() {
        let steps = github_steps(find("audit").unwrap()).unwrap();
        assert!(steps.contains("rustsec/audit-check@"));
        assert!(!steps.contains("run: cargo audit"));
        assert!(
            gitlab_body(find("audit").unwrap())
                .unwrap()
                .contains("cargo audit")
        );
    }

    #[test]
    fn github_steps_cover_env_and_toolchain_variants() {
        let docs = github_steps(find("docs").unwrap()).unwrap();
        assert!(docs.contains("      - env:\n          RUSTDOCFLAGS: -D warnings\n"));
        assert!(docs.contains("        run: cargo doc --workspace"));
        let fmt = github_steps(find("fmt").unwrap()).unwrap();
        assert!(fmt.contains("rustup default nightly"));
    }

    #[test]
    fn gitlab_body_covers_variables_install_and_artifacts() {
        let docs = gitlab_body(find("docs").unwrap()).unwrap();
        assert!(docs.contains("  variables:\n    RUSTDOCFLAGS: -D warnings\n"));
        let deny = gitlab_body(find("deny").unwrap()).unwrap();
        assert!(deny.contains("    - cargo install cargo-deny --locked\n"));
        let coverage = gitlab_body(find("coverage").unwrap()).unwrap();
        assert!(coverage.contains("  artifacts:\n    paths:\n      - lcov.info\n"));
    }
}
