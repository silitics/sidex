//! Tests for the `opaque_lowering` setting.

use sidex_gen_py::PyGenerator;
use sidex_gen_py::config::Config;
use sidex_gen_py::config::OpaqueLowering;

/// The default lowering uses the types in the `#[py(typ = "...")]` attributes.
#[test]
fn native_lowering_uses_py_types() {
    let code = generate(OpaqueLowering::Native);
    assert_contains(&code, "class Uuid(uuid.UUID)");
    assert_contains(&code, "class Email(datetime.datetime)");
}

/// The JSON lowering ignores the attributes and uses the JSON types of the definitions.
/// Definitions without JSON types accept any value.
#[test]
fn json_lowering_uses_json_types() {
    let code = generate(OpaqueLowering::Json);
    assert_contains(&code, "type Uuid = pydantic.JsonValue");
    assert_contains(&code, "class Email(str)");
    assert_contains(&code, "type NullableTimestamp = None | str");
    assert_contains(&code, "type Anything = pydantic.JsonValue");
    assert_contains(&code, "type StringOrNumber = float | str");
}

fn generate(opaque_lowering: OpaqueLowering) -> String {
    let config = Config {
        opaque_lowering,
        ..Config::default()
    };
    sidex_testing::compile_dir("tests/fixtures")
        .generate(&PyGenerator, &config)
        .unwrap()
        .remove("data.py")
        .unwrap()
}

#[track_caller]
fn assert_contains(code: &str, expected: &str) {
    assert!(
        code.contains(expected),
        "`{expected}` is missing in:\n{code}"
    );
}
