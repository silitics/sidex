//! The command `fmt`.

use std::env;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use eyre::Result;
use eyre::WrapErr;
use sidex_core::bundle;
use sidex_core::ir;
use sidex_fmt::FormatOptions;

use crate::compile::locate_bundle;

#[derive(Debug, Parser)]
pub(crate) struct FmtArgs {
    /// Files or directories to format. When empty, formats every `.sidex`
    /// schema in the current bundle.
    paths: Vec<PathBuf>,
    /// Check formatting without writing changes. Exits with status 1 if any
    /// file would change.
    #[clap(long)]
    check: bool,
}

pub(crate) fn run(args: &FmtArgs) -> Result<ExitCode> {
    let files = if args.paths.is_empty() {
        bundle::schema_paths(&locate_bundle(&env::current_dir()?)?)?
    } else {
        collect_files(&args.paths)?
    };
    eyre::ensure!(!files.is_empty(), "no `.sidex` files to format");

    let mut stdout = io::stdout().lock();
    let mut changed = 0;
    let mut failed = 0;
    for file in &files {
        let text = fs::read_to_string(file)
            .wrap_err_with(|| format!("cannot read `{}`", file.display()))?;
        match sidex_fmt::format(&text, &FormatOptions::default()) {
            Ok(formatted) if formatted == text => {}
            Ok(_) if args.check => {
                changed += 1;
                writeln!(stdout, "would reformat: {}", file.display())?;
            }
            Ok(formatted) => {
                changed += 1;
                fs::write(file, formatted)
                    .wrap_err_with(|| format!("cannot write `{}`", file.display()))?;
                writeln!(stdout, "formatted: {}", file.display())?;
            }
            Err(error) => {
                failed += 1;
                let origin = file.display().to_string();
                let source = ir::Source::new().with_text(Some(text));
                error.report().eprint(&[source.with_origin(Some(origin))])?;
            }
        }
    }

    if failed > 0 {
        eprintln!("{failed} file(s) failed to format");
        return Ok(ExitCode::from(2));
    }
    if args.check && changed > 0 {
        eprintln!("{changed} file(s) would be reformatted");
        return Ok(ExitCode::FAILURE);
    }
    if changed == 0 {
        writeln!(stdout, "✅ {} file(s) already formatted", files.len())?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Replaces directories in `paths` by the schemas they contain.
fn collect_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            collect_schemas(path, &mut files)?;
        } else if path.is_file() {
            files.push(path.clone());
        } else {
            eyre::bail!("`{}` does not exist", path.display());
        }
    }
    Ok(files)
}

fn collect_schemas(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(dir).and_then(Iterator::collect::<Result<Vec<_>, _>>);
    let mut entries = entries.wrap_err_with(|| format!("cannot read `{}`", dir.display()))?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect_schemas(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "sidex") {
            files.push(path);
        }
    }
    Ok(())
}
