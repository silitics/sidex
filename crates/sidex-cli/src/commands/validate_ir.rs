//! The command `validate-ir`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use eyre::Result;
use eyre::WrapErr;
use sidex::formats::json;
use sidex_core::ir;

#[derive(Debug, Parser)]
pub(crate) struct ValidateIrArgs {
    /// File with the output of the `ir` backend.
    file: PathBuf,
}

pub(crate) fn run(args: &ValidateIrArgs) -> Result<ExitCode> {
    let path = args.file.display();
    let text = fs::read_to_string(&args.file).wrap_err_with(|| format!("cannot read `{path}`"))?;
    let ir =
        json::from_str::<ir::Ir>(&text).wrap_err_with(|| format!("`{path}` is not a Sidex IR"))?;
    eyre::ensure!(
        text == json::to_string(&ir)?,
        "`{path}` is valid but differs from its canonical form"
    );
    Ok(ExitCode::SUCCESS)
}
