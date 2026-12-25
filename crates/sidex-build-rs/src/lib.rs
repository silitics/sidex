#![doc = include_str!("../README.md")]
//!
//! ## Example
//!
//! A typical `build.rs` build script may look like this:
//!
//! ```ignore
//! fn main() {
//!     sidex_build_rs::configure()
//!         .with_bundle("./path-to-bundle")
//!         .generate()
//!         .expect("Failed to generate code for Sidex bundles.");
//! }
//! ```
//!
//! It configures a [`Generator`] to generate code for the bundle located at
//! `./path-to-bundle` relative to the `Cargo.toml` manifest of the crate. The generated
//! code can then be included with the [`include_bundle!`] macro.
//!
//! For `no_std` targets without an allocator, call [`Generator::embedded`] and
//! include the code with [`sidex_embedded::include_bundle!`].
//!
//! [`include_bundle!`]: https://docs.rs/sidex/latest/sidex/macro.include_bundle.html
//! [`sidex_embedded::include_bundle!`]: https://docs.rs/sidex-embedded/latest/sidex_embedded/macro.include_bundle.html

use std::env;
use std::error::Error;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use sidex_core::Program;
use sidex_core::bundle;
use sidex_core::bundle::LoadError;
use sidex_core::diagnostics::Diagnostic;
use sidex_core::diagnostics::DiagnosticCtx;
use sidex_core::ir;
use sidex_gen::Generator as _;
use sidex_gen::Job;
use sidex_gen_rs::RustGenerator;
use sidex_gen_rs_embedded::EmbeddedRustGenerator;

/// Starts the configuration of a [`Generator`].
///
/// # Panics
///
/// Panics if not called by a build script.
pub fn configure() -> Generator {
    Generator {
        output_path: cargo_dir("OUT_DIR").join("sidex-bundles"),
        root_path: cargo_dir("CARGO_MANIFEST_DIR"),
        emit_rerun_if_changed: true,
        format_generated_code: true,
        embedded: false,
        bundles: Vec::new(),
    }
}

/// Interface for generating Rust code from Sidex bundles.
#[must_use]
pub struct Generator {
    /// The output path where to place the generated code.
    output_path: PathBuf,
    /// The root path with respect to which bundle paths are resolved.
    root_path: PathBuf,
    emit_rerun_if_changed: bool,
    format_generated_code: bool,
    embedded: bool,
    /// The bundles for which to generate code.
    bundles: Vec<Bundle>,
}

impl Generator {
    /// Sets the `emit_rerun_if_changed` option.
    ///
    /// If enabled, `cargo:rerun-if-changed=` directives will be emitted for all relevant
    /// files.
    ///
    /// By default, this option is enabled.
    pub fn emit_rerun_if_changed(mut self, enabled: bool) -> Self {
        self.emit_rerun_if_changed = enabled;
        self
    }

    /// Sets the `format_generated_code` option.
    ///
    /// If enabled, the generated code is formatted by calling `rustfmt`.
    ///
    /// A failure to run `rustfmt` (for instance, because it is not installed
    /// in the build environment) is reported as a `cargo:warning=` and does
    /// not abort the build — the generated code is valid Rust either way.
    ///
    /// By default, this option is enabled.
    pub fn format_generated_code(mut self, enabled: bool) -> Self {
        self.format_generated_code = enabled;
        self
    }

    /// Generates code with the `rust-embedded` backend instead of the `rust`
    /// backend.
    ///
    /// The `rust-embedded` backend generates types for `no_std` targets without
    /// an allocator, which use the `sidex-embedded` crate. It reads its
    /// configuration from the `[backend.rust-embedded]` table of `sidex.toml`.
    pub fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }

    /// Adds a bundle for which to generate code.
    pub fn with_bundle<B: Into<Bundle>>(mut self, bundle: B) -> Self {
        self.bundles.push(bundle.into());
        self
    }

    /// Generates code for all bundles.
    ///
    /// Prints errors to the standard error output, and warnings as warnings of Cargo
    /// because Cargo hides the output of successful build scripts.
    pub fn generate(self) -> Result<(), Box<dyn Error>> {
        let ctx = DiagnosticCtx::new();
        let mut program = Program::new();
        let compiled = ctx.exec(|| {
            let bundles = self
                .bundles
                .iter()
                .map(|bundle| program.load_bundle(&self.root_path.join(&bundle.path)))
                .collect::<Result<Vec<_>, _>>()?;
            let root = bundles.first().copied().unwrap_or(ir::STD_BUNDLE_IDX);
            Ok::<_, LoadError>((bundles, program.compile(root)))
        });
        let has_errors = print_diagnostics(ctx, program.sources())?;
        let (bundles, ir) = compiled?;
        if has_errors {
            return Err("the Sidex bundles have errors".into());
        }

        for bundle in bundles {
            self.generate_bundle(&program, &ir, bundle)?;
        }
        if self.emit_rerun_if_changed {
            // This includes the dependencies.
            for path in program
                .bundles()
                .iter()
                .filter_map(|bundle| bundle.path.as_ref())
            {
                emit_rerun_if_changed(&path.join(bundle::MANIFEST_NAME));
                emit_rerun_if_changed(&path.join(bundle::SCHEMAS_DIR));
                for schema_path in bundle::schema_paths(path)? {
                    emit_rerun_if_changed(&schema_path);
                }
            }
        }
        Ok(())
    }

    fn generate_bundle(
        &self,
        program: &Program,
        ir: &ir::Ir,
        bundle: ir::BundleIdx,
    ) -> Result<(), Box<dyn Error>> {
        let manifest = &program[bundle].manifest;
        let backend = if self.embedded {
            "rust-embedded"
        } else {
            "rust"
        };
        let config = manifest.backend.get(backend).cloned().unwrap_or_default();
        let output_path = self.output_path.join(&manifest.metadata.name);
        fs::create_dir_all(&output_path)?;

        let job = Job {
            unit: ir,
            bundle,
            output: &output_path,
            config: &config,
        };
        let ctx = DiagnosticCtx::new();
        ctx.exec(|| {
            let generated = if self.embedded {
                EmbeddedRustGenerator.generate(job)
            } else {
                RustGenerator::new().generate(job)
            };
            if let Err(diagnostic) = generated {
                diagnostic.emit();
            }
        });
        if print_diagnostics(ctx, program.sources())? {
            let name = &manifest.metadata.name;
            return Err(format!("failed to generate code for bundle `{name}`").into());
        }
        if self.format_generated_code {
            run_rustfmt(&output_path.join("mod.rs"));
        }
        Ok(())
    }
}

/// A bundle for which to generate code.
pub struct Bundle {
    path: PathBuf,
}

macro_rules! impl_from_for_bundle {
    ($($from:ty),*) => {
        $(
            impl From<$from> for Bundle {
                fn from(value: $from) -> Self {
                    Self { path: value.into() }
                }
            }
        )*
    };
}

impl_from_for_bundle!(&str, String, &Path, PathBuf, &OsStr, OsString);

/// Returns the directory in an environment variable that Cargo sets for build scripts.
fn cargo_dir(variable: &str) -> PathBuf {
    let Some(dir) = env::var_os(variable) else {
        panic!("Cargo should set the environment variable `{variable}`");
    };
    PathBuf::from(dir)
}

/// Prints the diagnostics in `ctx`, which refer to `sources`.
///
/// Returns whether there are any errors.
fn print_diagnostics(ctx: DiagnosticCtx, sources: &[ir::Source]) -> io::Result<bool> {
    let report = ctx.report();
    if report.has_error() {
        report.eprint(sources)?;
        return Ok(true);
    }
    for diagnostic in report.diagnostics() {
        println!("cargo:warning={}", warning_text(diagnostic, sources));
    }
    Ok(false)
}

/// The location and message of `diagnostic` on a single line because a line break would
/// end the warning.
fn warning_text(diagnostic: &Diagnostic, sources: &[ir::Source]) -> String {
    let location = diagnostic.span().and_then(|span| {
        let source = &sources[span.src.idx()];
        let before = source.text.as_ref()?.chars().take(span.start);
        let line = before.filter(|c| *c == '\n').count() + 1;
        Some(format!("{}:{line}: ", source.origin.as_ref()?))
    });
    location.unwrap_or_default() + &diagnostic.message().replace('\n', " ")
}

/// Formats a file in place or prints a warning if that fails.
fn run_rustfmt(path: &Path) {
    let status = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(path)
        .status();
    match status {
        Ok(status) if status.success() => {}
        Ok(status) => {
            println!(
                "cargo:warning=sidex-build-rs: rustfmt exited with status {status} on {}; \
                 leaving generated code unformatted",
                path.display(),
            );
        }
        Err(error) => {
            println!(
                "cargo:warning=sidex-build-rs: failed to run rustfmt ({error}); \
                 leaving generated code unformatted",
            );
        }
    }
}

fn emit_rerun_if_changed(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Warnings name the line and fit on one line themselves.
    #[test]
    fn warnings() {
        let source = ir::Source::new()
            .with_text(Some("// ä\nimport a::B\n".to_owned()))
            .with_origin(Some("main.sidex".to_owned()));
        let span = ir::Span::new(ir::SourceIdx::from(0), 5, 11);
        let warning = Diagnostic::warning("Unused\nimport.").with_span(Some(span));
        assert_eq!(
            warning_text(&warning, &[source]),
            "main.sidex:2: Unused import."
        );
    }
}
