#![doc = include_str!("../README.md")]

mod commands;
mod compile;

use std::io;
use std::io::ErrorKind;
use std::io::Write;
use std::process::ExitCode;

use clap::Parser;
use clap::Subcommand;

use crate::commands::check;
use crate::commands::fmt;
use crate::commands::generate;
use crate::commands::json;
use crate::commands::new;
use crate::commands::validate_ir;
use crate::compile::ReportedErrors;

/// The arguments of the CLI.
#[derive(Debug, Parser)]
#[clap(
    name = "sidex",
    version = env!("SIDEX_GIT_VERSION"),
    about = "A format- and language-agnostic data modeling and API definition framework.",
    long_about = concat!(
        "A format- and language-agnostic data modeling and API definition framework.\n\n",
        "For more information visit: https://oss.silitics.com/sidex/."
    ),
)]
struct Args {
    #[clap(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Create a new bundle.
    New(new::NewArgs),
    /// Check the current bundle for errors.
    Check(check::CheckArgs),
    /// Format schemas.
    Fmt(fmt::FmtArgs),
    /// Generate code.
    Generate(generate::GenerateArgs),
    /// Work with the JSON form of types.
    Json(json::JsonArgs),
    /// Validate a Sidex IR JSON file.
    ValidateIr(validate_ir::ValidateIrArgs),
}

fn main() -> ExitCode {
    let result = match Args::parse().command {
        Command::New(args) => new::run(&args),
        Command::Check(args) => check::run(&args),
        Command::Fmt(args) => fmt::run(&args),
        Command::Generate(args) => generate::run(&args),
        Command::Json(args) => json::run(&args),
        Command::ValidateIr(args) => validate_ir::run(&args),
    };
    match result {
        Ok(code) => code,
        Err(error) if error.is::<ReportedErrors>() => ExitCode::FAILURE,
        Err(error) if is_broken_pipe(&error) => ExitCode::SUCCESS,
        Err(error) => {
            // If the standard error output is closed, nothing can show the error.
            let _ = writeln!(io::stderr(), "error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Whether the reader of the output, for example `head`, closed it early.
fn is_broken_pipe(error: &eyre::Report) -> bool {
    error.chain().any(|error| {
        let kind = if let Some(error) = error.downcast_ref::<io::Error>() {
            Some(error.kind())
        } else {
            let error = error.downcast_ref::<serde_json::Error>();
            error.and_then(serde_json::Error::io_error_kind)
        };
        kind == Some(ErrorKind::BrokenPipe)
    })
}
