//! Helpers for testing the compiler and the code generators of Sidex.
//!
//! The helpers panic instead of returning errors.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use serde::Serialize;
use sidex_core::Program;
use sidex_core::bundle::Manifest;
use sidex_core::diagnostics::DiagnosticCtx;
use sidex_core::diagnostics::Report;
pub use sidex_core::ir;
use sidex_gen::Generator;
use sidex_gen::Job;

/// Bundle together with its intermediate representation.
#[derive(Debug)]
pub struct CompiledBundle {
    /// Intermediate representation of the bundle and its dependencies.
    pub ir: ir::Ir,
    /// Index of the bundle in the intermediate representation.
    pub bundle: ir::BundleIdx,
}

impl CompiledBundle {
    /// Runs `generator` and returns the generated files by name, or the message of the
    /// error.
    pub fn generate(
        &self,
        generator: &impl Generator,
        config: &impl Serialize,
    ) -> Result<BTreeMap<String, String>, String> {
        let output = tempfile::tempdir().unwrap();
        generator
            .generate(Job {
                unit: &self.ir,
                bundle: self.bundle,
                output: output.path(),
                config: &serde_json::to_value(config).unwrap(),
            })
            .map_err(|error| error.message().to_owned())?;
        let files = fs::read_dir(output.path()).unwrap().map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            (name.to_owned(), fs::read_to_string(&path).unwrap())
        });
        Ok(files.collect())
    }

    /// Returns the definition called `name`, ignoring the built-in definitions.
    pub fn def(&self, name: &str) -> &ir::Def {
        let mut defs = self.ir.user_defs();
        let def = defs.find(|def| def.name.as_str() == name);
        def.unwrap_or_else(|| panic!("no definition `{name}`"))
    }
}

/// Compiles the bundle in the directory `dir`.
///
/// Relative paths start at the directory of the tested crate. Panics if there are any
/// diagnostics.
pub fn compile_dir(dir: impl AsRef<Path>) -> CompiledBundle {
    let ctx = DiagnosticCtx::new();
    let compiled = ctx.exec(|| {
        let mut program = Program::new();
        let bundle = program.load_bundle(dir.as_ref()).unwrap();
        CompiledBundle {
            ir: program.compile(bundle),
            bundle,
        }
    });
    assert_eq!(messages(&ctx.report()), [""; 0]);
    compiled
}

/// Compiles a bundle called `demo` with a single schema called `main`.
///
/// Returns the diagnostics as well.
pub fn compile_text(text: &str) -> (CompiledBundle, Report) {
    compile_schemas(&[("main", text)])
}

/// Compiles version 0.1.0 of a bundle called `demo` with the given schemas, each a name
/// and a text.
///
/// Returns the diagnostics as well.
pub fn compile_schemas(schemas: &[(&str, &str)]) -> (CompiledBundle, Report) {
    let ctx = DiagnosticCtx::new();
    let compiled = ctx.exec(|| {
        let mut program = Program::new();
        let metadata = ir::Metadata::new("demo".to_owned(), "0.1.0".to_owned());
        let bundle = program.insert_bundle(Manifest::new(metadata), schemas);
        CompiledBundle {
            ir: program.compile(bundle),
            bundle,
        }
    });
    (compiled, ctx.report())
}

/// JSON document that all runtimes must treat alike.
#[derive(Debug)]
pub struct Document {
    /// Name of the type in the schema `conformance` of the bundle `tests/json`.
    pub typ: String,
    /// Text of the document.
    pub text: String,
    /// Text of the document after decoding and encoding it, or [`None`] if the document
    /// must not decode.
    pub canonical: Option<String>,
}

/// Loads the documents in `tests/json/conformance.toml`.
pub fn conformance_documents() -> Vec<Document> {
    #[derive(Default, Deserialize)]
    #[serde(default, deny_unknown_fields)]
    struct Cases {
        canonical: Vec<String>,
        accepted: Vec<(String, String)>,
        rejected: Vec<String>,
    }

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/json/conformance.toml");
    let text = fs::read_to_string(path).unwrap();
    let types = toml::from_str::<BTreeMap<String, Cases>>(&text).unwrap();
    let documents = types.into_iter().flat_map(|(typ, cases)| {
        let canonical = cases
            .canonical
            .into_iter()
            .map(|text| (text.clone(), Some(text)));
        let accepted = cases
            .accepted
            .into_iter()
            .map(|(text, canonical)| (text, Some(canonical)));
        let rejected = cases.rejected.into_iter().map(|text| (text, None));
        let documents = canonical
            .chain(accepted)
            .chain(rejected)
            .collect::<Vec<_>>();
        documents.into_iter().map(move |(text, canonical)| {
            Document {
                typ: typ.clone(),
                text,
                canonical,
            }
        })
    });
    documents.collect()
}

/// Returns the messages of all diagnostics.
pub fn messages(report: &Report) -> Vec<&str> {
    let messages = report.diagnostics().map(|diagnostic| diagnostic.message());
    messages.collect()
}
