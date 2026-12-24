//! Tests for the generated JSON Schemas.

use std::sync::OnceLock;

use sidex::Shaped;
use sidex::formats::json;
use sidex_gen_json_schema::JsonSchemaGenerator;

/// Generates the schemas of the fixture bundle and returns the definitions.
fn generate() -> &'static serde_json::Value {
    static DEFS: OnceLock<serde_json::Value> = OnceLock::new();
    DEFS.get_or_init(|| {
        let files = sidex_testing::compile_dir("tests/fixtures")
            .generate(&JsonSchemaGenerator, &())
            .unwrap();
        serde_json::from_str(&files["schema-defs.json"]).unwrap()
    })
}

/// Aliases have the schema of the aliased type and their own docs.
#[test]
fn aliases() {
    let defs = generate();
    let mut expected = json::schema(sidex::types::Timestamp::SHAPE);
    if let sidex::types::JsonValue::Map(entries) = &mut expected {
        entries.insert(
            "description".into(),
            "Instant at which something happened.".into(),
        );
    }
    assert_eq!(
        defs["json_schema_fixture.types.Instant"],
        serde_json::Value::from(expected),
    );
}

/// Opaque types have the JSON types of their attribute.
#[test]
fn opaque_types() {
    let defs = generate();
    assert_eq!(
        defs["json_schema_fixture.types.Identifier"]["type"],
        "string"
    );
    assert_eq!(
        defs["json_schema_fixture.types.Scalar"]["type"],
        serde_json::json!(["string", "number"])
    );
}

/// 64-bit integers are integers or, beyond 2^53 - 1, decimal strings.
#[test]
fn integers() {
    let properties = &generate()["json_schema_fixture.types.Event"]["properties"];
    assert_eq!(
        properties["sequence"],
        serde_json::Value::from(json::schema(u64::SHAPE)),
    );
}

/// Runtime and generated schemas agree for every built-in and nested containers.
#[test]
fn builtin_schema_parity() {
    let properties = &generate()["json_schema_fixture.types.Builtins"]["properties"];
    for (name, shape) in [
        ("boolean", bool::SHAPE),
        ("signed8", i8::SHAPE),
        ("signed16", i16::SHAPE),
        ("signed32", i32::SHAPE),
        ("signed64", i64::SHAPE),
        ("unsigned8", u8::SHAPE),
        ("unsigned16", u16::SHAPE),
        ("unsigned32", u32::SHAPE),
        ("unsigned64", u64::SHAPE),
        ("index", usize::SHAPE),
        ("float32", f32::SHAPE),
        ("float64", f64::SHAPE),
        ("text", String::SHAPE),
        ("binary", sidex::types::Bytes::SHAPE),
        ("identifier", sidex::types::Uuid::SHAPE),
        ("instant", sidex::types::Timestamp::SHAPE),
        ("calendar", sidex::types::Date::SHAPE),
        ("arbitrary", sidex::types::JsonValue::SHAPE),
        ("sequence", Vec::<u64>::SHAPE),
        ("map", sidex::types::Map::<String, i64>::SHAPE),
        ("integerKeys", sidex::types::Map::<u64, String>::SHAPE),
        ("signedIntegerKeys", sidex::types::Map::<i64, String>::SHAPE),
        ("aliasedKeys", sidex::types::Map::<u8, String>::SHAPE),
        ("wrappedKeys", sidex::types::Map::<u16, String>::SHAPE),
        (
            "nested",
            sidex::types::Map::<String, Vec<sidex::types::JsonValue>>::SHAPE,
        ),
    ] {
        assert_eq!(
            properties[name],
            serde_json::Value::from(json::schema(shape)),
            "schema of {name}",
        );
    }
    for (name, format) in [
        ("signed32", "int32"),
        ("unsigned32", "uint32"),
        ("signed64", "int64"),
        ("unsigned64", "uint64"),
        ("identifier", "uuid"),
        ("instant", "date-time"),
        ("calendar", "date"),
    ] {
        assert_eq!(properties[name]["format"], format, "format of {name}");
    }
}

/// Tagged variants require the fields that carry the tag and payload. Fallback
/// cases are an alternative to all other cases.
#[test]
fn tagged_variants() {
    let defs = generate();
    let external = &defs["json_schema_fixture.types.External"]["oneOf"];
    assert_eq!(external[1]["required"], serde_json::json!(["Text"]));
    assert_eq!(external[1]["additionalProperties"], false);
    assert_eq!(external[2]["required"], serde_json::json!(["Number"]));
    let adjacent = &defs["json_schema_fixture.types.Adjacent"]["oneOf"];
    assert_eq!(
        adjacent[1]["required"],
        serde_json::json!(["tag", "content"])
    );
    assert_eq!(
        defs["json_schema_fixture.types.Open"]["anyOf"],
        serde_json::json!([{ "enum": ["Empty"] }, { "type": "string" }]),
    );
}

/// Recursive records are inlined into internally and implicitly tagged variants.
#[test]
fn recursive_variants() {
    let defs = generate();
    let section = &defs["json_schema_fixture.types.Block"]["oneOf"][0];
    assert_eq!(
        section["required"],
        serde_json::json!(["tag", "title", "blocks"])
    );
    assert_eq!(
        section["properties"]["blocks"]["items"]["$ref"],
        "#/components/schemas/json_schema_fixture.types.Block"
    );
    let branch = &defs["json_schema_fixture.types.Tree"]["anyOf"][1];
    assert_eq!(
        branch["properties"]["children"]["items"]["$ref"],
        "#/components/schemas/json_schema_fixture.types.Tree"
    );
}

/// The schemas of instances contain the type arguments.
#[test]
fn instances() {
    let defs = generate();
    let definition = |name: &str| &defs[&format!("json_schema_fixture.types.{name}")];
    let page = definition("Page--core.builtins.u8");
    assert_eq!(page["properties"]["items"]["items"]["maximum"], 255);
    let link = "json_schema_fixture.types.Link--core.builtins.u8";
    assert_eq!(
        page["properties"]["next"]["$ref"],
        format!("#/components/schemas/{link}")
    );
    let link = &defs[link]["oneOf"];
    assert_eq!(link[1]["properties"]["content"]["maximum"], 255);
    let batch = definition("Batch--core.builtins.bool");
    assert_eq!(batch["items"]["type"], "boolean");
}

/// Opaque types may refer to a schema of their own.
#[test]
fn external_schemas() {
    assert_eq!(
        generate()["json_schema_fixture.types.Token"],
        serde_json::json!({ "type": "string", "$ref": "https://example.com/token.json" }),
    );
}

/// No value is valid for a variant without cases.
#[test]
fn empty_variants() {
    assert_eq!(
        generate()["json_schema_fixture.types.Never"],
        serde_json::json!({ "not": true }),
    );
}
