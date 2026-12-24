//! The command `new`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use eyre::Result;
use sidex_core::bundle::MANIFEST_NAME;
use sidex_core::bundle::Manifest;
use sidex_core::bundle::SCHEMAS_DIR;
use sidex_core::ir;

#[derive(Debug, Parser)]
pub(crate) struct NewArgs {
    /// Name of the bundle to create, which is also the name of its directory.
    name: String,
}

pub(crate) fn run(args: &NewArgs) -> Result<ExitCode> {
    eyre::ensure!(
        sidex_syntax::is_identifier(&args.name),
        "the name `{}` is not an identifier",
        args.name
    );
    let dir = PathBuf::from(&args.name);
    let manifest_path = dir.join(MANIFEST_NAME);
    eyre::ensure!(
        !manifest_path.exists(),
        "`{}` already exists",
        manifest_path.display()
    );
    let manifest = Manifest::new(ir::Metadata::new(args.name.clone(), "0.1.0".to_owned()));
    fs::create_dir_all(dir.join(SCHEMAS_DIR))?;
    fs::write(manifest_path, toml::to_string(&manifest)?)?;
    Ok(ExitCode::SUCCESS)
}
