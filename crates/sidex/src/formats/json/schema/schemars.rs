//! Schemas for `schemars`.

use ::schemars;

use crate::Shape;

/// Returns a [`schemars`](https://docs.rs/schemars) schema describing the JSON
/// representation of values of the shape.
///
/// Definitions are added to the generator, so that generated Rust types can
/// implement `schemars::JsonSchema` with this function.
pub fn schemars_schema(
    shape: &'static Shape,
    generator: &mut schemars::SchemaGenerator,
) -> schemars::Schema {
    let mut schema = serde_json::Value::from(super::schema(shape));
    let path = generator
        .settings()
        .definitions_path
        .trim_start_matches('#')
        .trim_end_matches('/')
        .to_owned();
    rewrite_refs(&mut schema, &format!("#{path}/"));
    if let Some(serde_json::Value::Object(defs)) = schema
        .as_object_mut()
        .and_then(|schema| schema.remove("$defs"))
    {
        let definitions = generator.definitions_mut();
        for (name, definition) in defs {
            definitions.entry(name).or_insert(definition);
        }
    }
    schemars::Schema::try_from(schema).expect("schemas of shapes are objects")
}

/// Rewrites references to definitions to use the given prefix.
fn rewrite_refs(value: &mut serde_json::Value, prefix: &str) {
    match value {
        serde_json::Value::Object(entries) => {
            for (key, value) in entries.iter_mut() {
                if key == "$ref"
                    && let serde_json::Value::String(reference) = value
                    && let Some(name) = reference.strip_prefix("#/$defs/")
                {
                    *reference = format!("{prefix}{name}");
                } else {
                    rewrite_refs(value, prefix);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                rewrite_refs(item, prefix);
            }
        }
        _ => {}
    }
}
