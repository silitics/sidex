//! Generator that exports the intermediate representation.
//!
//! [`IrGenerator`] writes the entire IR to the file `ir.json`, from which tools
//! in any language can generate code.

use sidex_gen::Generator;
use sidex_gen::Job;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;

/// Implements [`Generator`] by writing the IR as JSON.
pub struct IrGenerator;

impl Generator for IrGenerator {
    fn generate(&self, job: Job) -> Result<()> {
        let json = sidex::formats::json::to_string(job.unit)
            .map_err(|error| Diagnostic::error(format!("Unable to encode IR: {error}")))?;
        job.write_file("ir.json", &json)
    }
}
