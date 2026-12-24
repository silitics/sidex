//! The command `validate-ir`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use eyre::Result;
use sidex::formats::json;
use sidex_core::ir;

#[derive(Debug, Parser)]
pub(crate) struct ValidateIrArgs {
    /// File with the output of the `ir` backend.
    file: PathBuf,
}

pub(crate) fn run(args: &ValidateIrArgs) -> Result<ExitCode> {
    let text = fs::read_to_string(&args.file)?;
    let ir = json::from_str::<ir::Ir>(&text)?;
    eyre::ensure!(
        text == json::to_string(&ir)?,
        "`{}` is valid but differs from its canonical form",
        args.file.display()
    );
    Ok(ExitCode::SUCCESS)
}
