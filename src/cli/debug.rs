//! The `debug` command: run one script and print what it returns.

use crate::feature::debug;
use crate::feature::script::shell::SystemShell;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

/// Prints the section `script` returns as JSON on stdout. A failure goes to
/// stderr with a non-zero exit status, keeping stdout clean for piping.
pub fn run(script: &Path) -> ExitCode {
    match debug::inspect(script, Arc::new(SystemShell)) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("sprawl: {error}");
            ExitCode::FAILURE
        }
    }
}
