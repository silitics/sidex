//! The command `check`.

use std::collections::BTreeMap;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use eyre::Result;
use eyre::WrapErr;
use sidex_core::Program;
use sidex_core::lints;
use sidex_core::lints::UnusedImport;
use sidex_fmt::FormatOptions;

use crate::compile::compile_bundle;

#[derive(Debug, Parser)]
pub(crate) struct CheckArgs {
    /// Directory of the bundle. Defaults to the bundle containing the working directory.
    bundle_dir: Option<PathBuf>,
    /// Auto-fix lint findings where possible. Currently removes unused
    /// imports.
    #[clap(long)]
    fix: bool,
}

pub(crate) fn run(args: &CheckArgs) -> Result<ExitCode> {
    let compiled = compile_bundle(args.bundle_dir.as_deref())?;
    let unused_imports = lints::unused_imports(&compiled.program, compiled.bundle);
    if args.fix {
        remove_imports(&compiled.program, unused_imports)?;
        return Ok(ExitCode::SUCCESS);
    }

    compiled.run(|| {
        for import in &unused_imports {
            import.report();
        }
        sidex_attrs_validate::check(&compiled.ir);
        sidex_attrs_api::check(&compiled.ir);
        Ok(())
    })?;
    writeln!(io::stdout(), "✅ Looks good!")?;
    Ok(ExitCode::SUCCESS)
}

/// Removes `imports` from the schemas of `program`, which formats the schemas.
fn remove_imports(program: &Program, imports: Vec<UnusedImport>) -> Result<()> {
    let mut stdout = io::stdout().lock();
    if imports.is_empty() {
        writeln!(stdout, "✅ Nothing to fix.")?;
        return Ok(());
    }

    let mut paths_by_source = BTreeMap::<usize, HashSet<String>>::new();
    for import in imports {
        let paths = paths_by_source.entry(import.span.src.idx()).or_default();
        paths.insert(import.path);
    }
    let mut import_count = 0;
    let source_count = paths_by_source.len();
    for (source, excluded_imports) in paths_by_source {
        let source = &program.sources()[source];
        let (Some(file), Some(text)) = (&source.origin, &source.text) else {
            unreachable!("the bundle was loaded from the filesystem");
        };
        let count = excluded_imports.len();
        import_count += count;
        let options = FormatOptions {
            excluded_imports,
            ..FormatOptions::default()
        };
        fs::write(file, sidex_fmt::format(text, &options)?)
            .wrap_err_with(|| format!("cannot write `{file}`"))?;
        writeln!(stdout, "fixed {file}: removed {count} unused import(s)")?;
    }
    writeln!(
        stdout,
        "✅ removed {import_count} unused import(s) across {source_count} file(s)"
    )?;
    Ok(())
}
