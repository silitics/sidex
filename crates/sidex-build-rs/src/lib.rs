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

use std::error::Error;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use sidex_core::transformer::Transformer;
use sidex_gen_rs::RustGenerator;
use sidex_gen_rs_embedded::EmbeddedRustGenerator;

mod utils;

/// Starts the configuration of a [`Generator`].
pub fn configure() -> Generator {
    Generator::new()
}

/// Interface for generating Rust code from Sidex bundles.
#[must_use]
pub struct Generator {
    /// The output path where to place the generated code.
    output_path: PathBuf,
    /// The root path with respect to which bundle paths are resolved.
    root_path: PathBuf,
    /// The `emit_rerun_if_changed` option.
    emit_rerun_if_changed: bool,
    /// The `format_generated_code` option.
    format_generated_code: bool,
    /// The `embedded` option.
    embedded: bool,
    /// The bundles for which to generate code.
    bundles: Vec<Bundle>,
}

impl Generator {
    /// Constructs a new [`Generator`] with default settings.
    fn new() -> Self {
        Self {
            output_path: utils::default_output_path(),
            root_path: utils::default_root_path(),
            emit_rerun_if_changed: true,
            format_generated_code: true,
            embedded: false,
            bundles: Vec::new(),
        }
    }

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
    pub fn generate(self) -> Result<(), Box<dyn Error>> {
        std::fs::create_dir_all(&self.output_path)?;

        let ctx = sidex_core::diagnostics::DiagnosticCtx::new();

        let mut transformer = Transformer::new();

        let loaded = ctx.exec(|| {
            let bundle_indices = self
                .bundles
                .iter()
                .map(|bundle| transformer.load_bundle_recursive(&self.root_path.join(&bundle.path)))
                .collect::<Result<Vec<_>, _>>()?;
            let root = bundle_indices
                .first()
                .copied()
                .unwrap_or(sidex_core::ir::STD_BUNDLE_IDX);
            let unit = transformer.transform(root);
            Ok::<_, sidex_core::transformer::Error>((bundle_indices, unit))
        });
        let report = ctx.report();
        report.eprint(&transformer.sources)?;
        let (bundle_indices, unit) = loaded?;
        if report.has_error() {
            return Err("the Sidex bundles have errors".into());
        }

        for (bundle_idx, bundle) in bundle_indices.iter().zip(&self.bundles) {
            let null = serde_json::Value::Null;
            let bundle_path = self.root_path.join(&bundle.path);
            let backend = if self.embedded {
                "rust-embedded"
            } else {
                "rust"
            };
            let config = transformer
                .get_bundle_manifest(*bundle_idx)
                .backend
                .get(backend)
                .unwrap_or(&null);

            let bundle_name = &transformer.get_bundle_manifest(*bundle_idx).metadata.name;

            let output_path = self.output_path.join(bundle_name);

            std::fs::create_dir_all(&output_path).unwrap();

            let job = sidex_gen::Job {
                unit: &unit,
                bundle: *bundle_idx,
                output: &output_path,
                config,
            };

            let generated = if self.embedded {
                sidex_gen::Generator::generate(&EmbeddedRustGenerator, job)
            } else {
                sidex_gen::Generator::generate(&RustGenerator::new(), job)
            };
            if let Err(diagnostic) = generated {
                let ctx = sidex_core::diagnostics::DiagnosticCtx::new();
                ctx.exec(|| diagnostic.emit());
                ctx.report().eprint(&transformer.sources)?;
                return Err(format!("failed to generate code for bundle `{bundle_name}`").into());
            }

            if self.format_generated_code {
                let mod_rs = output_path.join("mod.rs");
                match utils::run_rustfmt(&mod_rs) {
                    Ok(status) if status.success() => {}
                    Ok(status) => {
                        println!(
                            "cargo:warning=sidex-build-rs: rustfmt exited with status {status} \
                             on {}; leaving generated code unformatted",
                            mod_rs.display(),
                        );
                    }
                    Err(err) => {
                        println!(
                            "cargo:warning=sidex-build-rs: failed to run rustfmt ({err}); \
                             leaving generated code unformatted",
                        );
                    }
                }
            }

            if self.emit_rerun_if_changed {
                let schemas_dir = bundle_path.join("schemas");
                for entry in fs::read_dir(&schemas_dir).unwrap() {
                    let entry = entry.unwrap();

                    utils::emit_rerun_if_changed(entry.path());
                }
                utils::emit_rerun_if_changed(&schemas_dir);
                utils::emit_rerun_if_changed(bundle_path.join("sidex.toml"));
            }
        }

        if self.emit_rerun_if_changed {
            utils::emit_rerun_if_changed("build.rs");
        }

        Ok(())
    }
}

/// A bundle for which to generate code.
pub struct Bundle {
    path: PathBuf,
}

impl Bundle {
    /// Creates a new [`Bundle`] with the specified path.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

/// Helper macro for implementing the [`From`] trait for [`Bundle`].
macro_rules! impl_from_for_bundle {
    ($from:ty) => {
        impl From<$from> for Bundle {
            fn from(value: $from) -> Self {
                Bundle::new(value.into())
            }
        }
    };
}

impl_from_for_bundle!(&str);
impl_from_for_bundle!(String);
impl_from_for_bundle!(&Path);
impl_from_for_bundle!(PathBuf);
impl_from_for_bundle!(&OsStr);
impl_from_for_bundle!(OsString);
