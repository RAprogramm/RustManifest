// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Binary entry point — thin shim over [`rustmanifest_ci::run`].

use std::{
    io::{Write, stderr},
    process::ExitCode
};

use clap::Parser;
use rustmanifest_ci::{Cli, EXIT_ERROR, run};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(err) => {
            let mut handle = stderr().lock();
            let _written = writeln!(handle, "rustmanifest-ci: {err}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}
