//! Tests for the `opaque_lowering` setting.

use sidex_gen_rs::RustGenerator;
use sidex_gen_rs::config::Config;
use sidex_gen_rs::config::OpaqueLowering;

/// The default lowering uses the types in the `#[rust(type = "...")]` attributes.
#[test]
fn native_lowering_uses_rust_types() {
    let code = generate(OpaqueLowering::Native);
    assert_contains(&code, "type Uuid < > = uuid :: Uuid");
    assert_contains(&code, "type Email < > = :: email :: Email");
}

/// The JSON lowering ignores the attributes and uses the JSON types of the definitions.
/// Definitions without JSON types, or with several besides `null`, accept any value.
#[test]
fn json_lowering_uses_json_types() {
    let code = generate(OpaqueLowering::Json);
    for (name, typ) in [
        ("Uuid", ":: sidex :: types :: JsonValue"),
        ("Email", ":: sidex :: types :: Str"),
        (
            "NullableTimestamp",
            ":: std :: option :: Option < :: sidex :: types :: Str >",
        ),
        ("Anything", ":: sidex :: types :: JsonValue"),
        ("StringOrNumber", ":: sidex :: types :: JsonValue"),
    ] {
        assert_contains(&code, &format!("type {name} < > = {typ}"));
    }
}

/// Generates code with a single space between tokens.
fn generate(opaque_lowering: OpaqueLowering) -> String {
    let config = Config {
        opaque_lowering,
        ..Config::default()
    };
    let files = sidex_testing::compile_dir("tests/fixtures")
        .generate(&RustGenerator::new(), &config)
        .unwrap();
    let tokens: Vec<&str> = files["mod.rs"].split_whitespace().collect();
    tokens.join(" ")
}

#[track_caller]
fn assert_contains(code: &str, expected: &str) {
    assert!(
        code.contains(expected),
        "`{expected}` is missing in:\n{code}"
    );
}
