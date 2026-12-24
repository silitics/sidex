#![doc = include_str!("../README.md")]

mod commands;
mod compile;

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

fn main() -> eyre::Result<ExitCode> {
    color_eyre::install()?;

    let result = match Args::parse().command {
        Command::New(args) => new::run(&args),
        Command::Check(args) => check::run(&args),
        Command::Fmt(args) => fmt::run(&args),
        Command::Generate(args) => generate::run(&args),
        Command::Json(args) => json::run(&args),
        Command::ValidateIr(args) => validate_ir::run(&args),
    };
    match result {
        Err(error) if error.is::<ReportedErrors>() => Ok(ExitCode::FAILURE),
        result => result,
    }
}
