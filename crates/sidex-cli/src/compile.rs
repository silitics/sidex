//! Compilation of bundles for commands.

use std::env;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;

use eyre::ContextCompat;
use eyre::Result;
use sidex_core::Program;
use sidex_core::bundle;
use sidex_core::bundle::LoadError;
use sidex_core::bundle::MANIFEST_NAME;
use sidex_core::ir;
use sidex_diagnostics::DiagnosticCtx;

/// A bundle without errors.
pub(crate) struct CompiledBundle {
    pub(crate) program: Program,
    /// The index of the bundle.
    pub(crate) bundle: ir::BundleIdx,
    pub(crate) ir: ir::Ir,
}

/// Compiles the bundle that contains the directory `dir` or else the working directory.
///
/// Prints all diagnostics. The error is [`ReportedErrors`] if the bundle has errors.
pub(crate) fn compile_bundle(dir: Option<&Path>) -> Result<CompiledBundle> {
    let dir = match dir {
        Some(dir) => dir.to_owned(),
        None => env::current_dir()?,
    };
    let path = locate_bundle(&dir)?;

    let mut program = Program::new();
    let ctx = DiagnosticCtx::new();
    let compiled = ctx.exec(|| {
        let bundle = program.load_bundle(&path)?;
        Ok::<_, LoadError>((bundle, program.compile(bundle)))
    });
    let printed = print_diagnostics(ctx, program.sources());
    let (bundle, ir) = compiled?;
    printed?;
    Ok(CompiledBundle {
        program,
        bundle,
        ir,
    })
}

/// Finds the bundle that contains the directory `dir`.
pub(crate) fn locate_bundle(dir: &Path) -> Result<PathBuf> {
    bundle::locate_bundle(dir)?.wrap_err_with(|| {
        format!(
            "cannot find `{MANIFEST_NAME}` in `{}` or its parent directories",
            dir.display()
        )
    })
}

impl CompiledBundle {
    /// Runs `action` and prints its diagnostics.
    ///
    /// The error is [`ReportedErrors`] if there are any errors.
    pub(crate) fn run<T>(
        &self,
        action: impl FnOnce() -> sidex_diagnostics::Result<T>,
    ) -> Result<T> {
        let ctx = DiagnosticCtx::new();
        let result = ctx.exec(|| action().map_err(|diagnostic| diagnostic.emit()));
        print_diagnostics(ctx, self.program.sources())?;
        Ok(result.expect("the error should have been reported"))
    }
}

/// Prints the diagnostics in `ctx`, which refer to `sources`.
///
/// The error is [`ReportedErrors`] if there are any errors.
fn print_diagnostics(ctx: DiagnosticCtx, sources: &[ir::Source]) -> Result<()> {
    let report = ctx.report();
    report.eprint(sources)?;
    if report.has_error() {
        return Err(ReportedErrors.into());
    }
    Ok(())
}

/// Error when diagnostics with errors have already been printed.
#[derive(Debug)]
pub(crate) struct ReportedErrors;

impl fmt::Display for ReportedErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the bundle has errors")
    }
}

impl std::error::Error for ReportedErrors {}
