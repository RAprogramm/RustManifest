// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Shared YAML builders used by both provider renderers.

use masterror::AppResult;

use crate::{
    actions::{AUDIT, CHECKOUT, CODECOV, INSTALL, RUST_CACHE},
    catalog::{CommandSpec, JobSpec, Toolchain},
    context::Context
};

/// Returns one shell command built from a program and its arguments.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::{
///     catalog::CommandSpec, context::Context, manifest::Manifest, render::command_line
/// };
///
/// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
/// let context = Context::new(&manifest, ".github/workflows");
/// let command = CommandSpec {
///     program:     "cargo",
///     args:        &["test", "--workspace"],
///     env:         &[],
///     github_only: false
/// };
/// assert_eq!(command_line(&command, &context), "cargo test --workspace");
/// ```
#[must_use]
pub fn command_line(command: &CommandSpec, context: &Context<'_>) -> String {
    let mut words = Vec::with_capacity(command.args.len() + 1);
    words.push(context.expand(command.program));
    for arg in command.args {
        words.push(context.expand(arg));
    }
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
/// use rustmanifest_ci::{
///     catalog::find, context::Context, manifest::Manifest, render::github_steps
/// };
///
/// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
/// let context = Context::new(&manifest, ".github/workflows");
/// let steps = github_steps(find("test").unwrap(), &context).unwrap();
/// assert!(steps.contains("rustup toolchain install stable"));
/// ```
pub fn github_steps(spec: &JobSpec, context: &Context<'_>) -> AppResult<String> {
    let mut out = String::new();
    push_uses(&mut out, CHECKOUT, &[("persist-credentials", "false")]);
    let toolchain = toolchain_name(spec.toolchain, context);
    let mut setup: Vec<String> = Vec::with_capacity(spec.components.len() + 2);
    setup.push(concat_lines(&[
        "rustup toolchain install ",
        &toolchain,
        " --profile minimal"
    ]));
    for component in spec.components {
        setup.push(concat_lines(&[
            "rustup component add ",
            component,
            " --toolchain ",
            &toolchain
        ]));
    }
    setup.push(concat_lines(&["rustup default ", &toolchain]));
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
            push_run(&mut out, &command_line(command, context), command.env);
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
/// use rustmanifest_ci::{
///     catalog::find, context::Context, manifest::Manifest, render::gitlab_body
/// };
///
/// let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
/// let context = Context::new(&manifest, ".gitlab-ci.yml");
/// let body = gitlab_body(find("docs").unwrap(), &context).unwrap();
/// assert!(body.contains("RUSTDOCFLAGS: -D warnings"));
/// ```
pub fn gitlab_body(spec: &JobSpec, context: &Context<'_>) -> AppResult<String> {
    let mut out = String::new();
    push_line(&mut out, &[spec.id, ":"]);
    push_line(&mut out, &["  stage: ", spec.stage]);
    let image = gitlab_image(spec.toolchain, context);
    push_line(&mut out, &["  image: ", &image]);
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
    let gitlab_tools: Vec<&str> = spec
        .install_tools
        .iter()
        .copied()
        .filter(|tool| {
            spec.commands.iter().any(|command| {
                !command.github_only
                    && (command.program.contains(tool)
                        || tool.contains(command.program)
                        || command
                            .args
                            .iter()
                            .any(|arg| arg.contains(tool) || tool.contains(arg)))
            })
        })
        .collect();
    if !gitlab_tools.is_empty() {
        let tools = gitlab_tools.join(" ");
        push_line(&mut out, &["    - cargo install ", &tools, " --locked"]);
    }
    for command in spec.commands {
        if command.github_only {
            continue;
        }
        let command = command_line(command, context);
        push_line(&mut out, &["    - ", &command]);
    }
    if spec.upload_coverage {
        out.push_str("  artifacts:\n    paths:\n");
        push_line(&mut out, &["      - lcov.info"]);
    }
    Ok(out)
}

fn toolchain_name(toolchain: Toolchain, context: &Context<'_>) -> String {
    match toolchain {
        Toolchain::Msrv => context.manifest.msrv().to_owned(),
        other => other.as_str().to_owned()
    }
}

fn gitlab_image(toolchain: Toolchain, context: &Context<'_>) -> String {
    match toolchain {
        Toolchain::Stable => "rust:stable".to_owned(),
        Toolchain::Nightly => "rustlang/rust:nightly".to_owned(),
        Toolchain::Msrv => concat_lines(&["rust:", context.manifest.msrv()])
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
    use crate::{catalog::find, context::Context, manifest::Manifest};

    fn context(path: &'static str) -> Context<'static> {
        let manifest = Manifest::parse("[package]\nname = \"demo\"\n").unwrap();
        Context::new(Box::leak(Box::new(manifest)), path)
    }

    #[test]
    fn heavy_job_uses_shared_steps() {
        let steps =
            github_steps(find("coverage").unwrap(), &context(".github/workflows")).unwrap();
        assert_eq!(steps.matches("      - uses: actions/checkout@").count(), 1);
        assert!(steps.contains("Swatinem/rust-cache@"));
        assert!(steps.contains("tool: cargo-llvm-cov,cargo-nextest"));
        assert!(steps.contains("codecov/codecov-action@"));
    }

    #[test]
    fn audit_job_replaces_commands_with_action() {
        let steps = github_steps(find("audit").unwrap(), &context(".github/workflows")).unwrap();
        assert!(steps.contains("rustsec/audit-check@"));
        assert!(!steps.contains("run: cargo audit"));
        let body = gitlab_body(find("audit").unwrap(), &context(".gitlab-ci.yml")).unwrap();
        assert!(body.contains("cargo audit"));
    }

    #[test]
    fn github_steps_cover_env_and_toolchain_variants() {
        let docs = github_steps(find("docs").unwrap(), &context(".github/workflows")).unwrap();
        assert!(docs.contains("      - env:\n          RUSTDOCFLAGS: -D warnings\n"));
        assert!(docs.contains("        run: cargo doc --workspace"));
        let fmt = github_steps(find("fmt").unwrap(), &context(".github/workflows")).unwrap();
        assert!(fmt.contains("rustup default nightly"));
    }

    #[test]
    fn gitlab_body_covers_variables_install_and_artifacts() {
        let docs = gitlab_body(find("docs").unwrap(), &context(".gitlab-ci.yml")).unwrap();
        assert!(docs.contains("  variables:\n    RUSTDOCFLAGS: -D warnings\n"));
        let deny = gitlab_body(find("deny").unwrap(), &context(".gitlab-ci.yml")).unwrap();
        assert!(deny.contains("    - cargo install cargo-deny --locked\n"));
        let coverage = gitlab_body(find("coverage").unwrap(), &context(".gitlab-ci.yml")).unwrap();
        assert!(coverage.contains("  artifacts:\n    paths:\n      - lcov.info\n"));
    }

    #[test]
    fn github_only_commands_are_skipped_on_gitlab() {
        let body = gitlab_body(find("lint-config").unwrap(), &context(".gitlab-ci.yml")).unwrap();
        assert!(!body.contains("zizmor"));
        assert!(body.contains("uvx yamllint .gitlab-ci.yml"));
        let steps =
            github_steps(find("lint-config").unwrap(), &context(".github/workflows")).unwrap();
        assert!(steps.contains("zizmor .github/workflows"));
    }

    #[test]
    fn msrv_toolchain_is_resolved_from_manifest() {
        let manifest = crate::manifest::Manifest::parse(
            "[workspace.package]\nrust-version = \"1.88\"\n[package]\nname = \"demo\"\n"
        )
        .unwrap();
        let context =
            crate::context::Context::new(Box::leak(Box::new(manifest)), ".github/workflows");
        let steps = github_steps(find("msrv").unwrap(), &context).unwrap();
        assert!(steps.contains("rustup toolchain install 1.88 --profile minimal"));
        let gitlab = crate::context::Context::new(context.manifest, ".gitlab-ci.yml");
        let body = gitlab_body(find("msrv").unwrap(), &gitlab).unwrap();
        assert!(body.contains("image: rust:1.88"));
    }
}
