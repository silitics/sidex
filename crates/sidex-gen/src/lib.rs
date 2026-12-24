//! Interface between the Sidex compiler and code generators.
//!
//! A code generator implements [`Generator`]. The Sidex command line tool and
//! build scripts call it with a [`Job`], which names the bundle to generate code
//! for, the output directory, and the generator's configuration from the bundle
//! manifest.
//!
//! The crate re-exports what generators need to consume a job: the intermediate
//! representation [`ir`], [`diagnostics`] for reporting errors, and [`rename`]
//! for converting names between the conventions of languages.

use std::fs;
use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;
pub use sidex_diagnostics as diagnostics;
pub use sidex_ir as ir;
pub use sidex_ir::rename;

use crate::diagnostics::Diagnostic;

/// A code generation backend.
pub trait Generator {
    /// Generates code.
    fn generate(&self, job: Job) -> diagnostics::Result<()>;
}

/// A code generation job.
#[derive(Debug)]
pub struct Job<'j> {
    /// The unit to generate code for.
    pub unit: &'j ir::Ir,
    /// The bundle of the unit to generate code for.
    pub bundle: ir::BundleIdx,
    /// The output path.
    pub output: &'j Path,
    /// Configuration for the generator.
    pub config: &'j serde_json::Value,
}

impl Job<'_> {
    /// Parses the configuration of the generator, which is called `backend` in
    /// the bundle manifest.
    ///
    /// Returns the default if the manifest does not configure the backend.
    pub fn parse_config<C: Default + DeserializeOwned>(
        &self,
        backend: &str,
    ) -> diagnostics::Result<C> {
        let config = Option::<C>::deserialize(self.config).map_err(|error| {
            Diagnostic::error(format!(
                "Invalid configuration of the `{backend}` backend: {error}."
            ))
        })?;
        Ok(config.unwrap_or_default())
    }

    /// Writes the file `name` in the output directory.
    pub fn write_file(&self, name: &str, contents: &str) -> diagnostics::Result<()> {
        let path = self.output.join(name);
        fs::write(&path, contents).map_err(|error| {
            let path = path.display();
            Box::new(Diagnostic::error(format!(
                "Cannot write `{path}`: {error}."
            )))
        })
    }
}
