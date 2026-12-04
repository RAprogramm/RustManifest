// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Generator of per-platform CI configurations.
//!
//! The job catalog in [`catalog`] holds one definition per check: commands,
//! toolchain and required tools. [`render`] turns that data into YAML steps,
//! and [`actions`] keeps third-party action references pinned to commit SHAs.
//! Provider modules [`github`] and [`gitlab`] assemble the final files. The
//! binary in `src/main.rs`
//! delegates to [`run`], which keeps the command surface testable without
//! spawning a child process.
//!
//! # Example
//!
//! ```no_run
//! use clap::Parser;
//! use rustmanifest_ci::{Cli, run};
//!
//! let cli = Cli::parse_from(["rustmanifest-ci", "list"]);
//! let code = run(&cli)?;
//! assert_eq!(code, std::process::ExitCode::SUCCESS);
//! # Ok::<(), masterror::AppError>(())
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        reason = "unit tests assert broken invariants loudly"
    )
)]

pub mod actions;
pub mod args;
pub mod catalog;
pub mod context;
pub mod error;
pub mod files;
pub mod github;
pub mod gitlab;
pub mod header;
pub mod manifest;
pub mod render;
pub mod run;

pub use rustmanifest_workspace as workspace;

pub use crate::{
    args::{Cli, Command, Platform},
    error::CiError,
    run::{EXIT_ERROR, run}
};
