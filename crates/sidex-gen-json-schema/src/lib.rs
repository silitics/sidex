//! Sidex code generator for JSON Schema 2020-12.
//!
//! [`JsonSchemaGenerator`] writes one self-contained schema per definition,
//! which embeds the definitions it refers to under `$defs`. In addition, it
//! writes `schema-defs.json` with the definitions for the `components/schemas`
//! object of an OpenAPI document. The backend has no configuration.

mod definitions;
mod schemas;

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;

use sidex_gen::Generator;
use sidex_gen::Job;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_types_json_schema::RootSchema;

use crate::definitions::Definition;
use crate::definitions::generate_definitions;

/// Implements [`Generator`] for JSON Schema.
#[derive(Clone, Debug, Default)]
pub struct JsonSchemaGenerator;

impl Generator for JsonSchemaGenerator {
    fn generate(&self, job: Job) -> Result<()> {
        let defs = generate_definitions(job.unit, "#/$defs/")?;
        for (name, def) in &defs {
            let embedded = reachable_from(def, &defs)
                .into_iter()
                .map(|name| (name.to_owned(), defs[name].schema.clone().into()))
                .collect::<sidex::types::Map<_, _>>();
            let root = RootSchema::new(def.schema.clone().with_id(Some(name.clone())))
                .with_meta_schema(Some(
                    "https://json-schema.org/draft/2020-12/schema".to_owned(),
                ))
                .with_defs((!embedded.is_empty()).then_some(embedded));
            let json = sidex::formats::json::to_string_pretty(&root).map_err(|error| {
                Diagnostic::error(format!("Unable to encode JSON Schema: {error}"))
            })?;
            fs::write(job.output.join(format!("{name}.schema.json")), json)?;
        }

        let components = generate_definitions(job.unit, "#/components/schemas/")?
            .into_iter()
            .map(|(name, def)| (name, def.schema))
            .collect::<BTreeMap<_, _>>();
        fs::write(
            job.output.join("schema-defs.json"),
            serde_json::to_string_pretty(&components)?,
        )?;
        Ok(())
    }
}

/// The names of the definitions that `root` directly or indirectly refers to.
/// They include the name of `root` itself only if it is recursive.
fn reachable_from<'d>(
    root: &'d Definition,
    defs: &'d BTreeMap<String, Definition>,
) -> BTreeSet<&'d str> {
    let mut reachable = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(def) = pending.pop() {
        for name in &def.references {
            if reachable.insert(name.as_str()) {
                pending.push(&defs[name]);
            }
        }
    }
    reachable
}
