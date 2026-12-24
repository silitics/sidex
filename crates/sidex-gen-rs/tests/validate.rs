//! Tests for the validation rules in the generated shapes.

use sidex_gen_rs::RustGenerator;
use sidex_gen_rs::config::Config;

/// Chained comparisons of a field become a single rule with several operands.
#[test]
fn chained_comparison() {
    assert_contains(
        "Rule :: new (\"1 <= _.size <= 254\" , :: sidex :: validation :: Expr :: Compare { \
         operands : & [:: sidex :: validation :: Operand :: Int (1i128) , \
         :: sidex :: validation :: Operand :: Member (& [\"size\"]) , \
         :: sidex :: validation :: Operand :: Int (254i128)] , \
         ops : & [:: sidex :: validation :: CmpOp :: Le , :: sidex :: validation :: CmpOp :: Le] , })",
    );
}

/// Regular expression rules keep the message and the code in the attribute.
#[test]
fn regular_expression() {
    assert_contains(
        ":: sidex :: validation :: Expr :: Matches { operand : \
         :: sidex :: validation :: Operand :: Value , pattern : \"^[^@]+@[^@]+$\" }) \
         . with_message (\"Bad email.\") . with_code (\"format:email\")",
    );
}

/// Rules on records compare the fields.
#[test]
fn record_rule() {
    assert_contains(
        "operands : & [:: sidex :: validation :: Operand :: Member (& [\"min\"]) , \
         :: sidex :: validation :: Operand :: Member (& [\"max\"])]",
    );
}

/// Rules on wrappers are part of the shape of the wrapper.
#[test]
fn wrapper_rule() {
    assert_contains(
        "ShapeKind :: Wrapper (:: sidex :: shape :: shape_of :: < :: sidex :: types :: Str >)) \
         . with_attrs",
    );
    assert_contains(
        ". with_rules (& [:: sidex :: validation :: Rule :: new (\"1 <= _.size <= 64\"",
    );
}

/// The generated code is valid Rust syntax.
#[test]
fn syntax() {
    syn::parse_file(&generate()).unwrap();
}

/// Generates code with a single space between tokens.
fn generate() -> String {
    let files = sidex_testing::compile_dir("tests/validate_fixture")
        .generate(&RustGenerator::new(), &Config::default())
        .unwrap();
    let tokens: Vec<&str> = files["mod.rs"].split_whitespace().collect();
    tokens.join(" ")
}

#[track_caller]
fn assert_contains(expected: &str) {
    let code = generate();
    assert!(
        code.contains(expected),
        "`{expected}` is missing in:\n{code}"
    );
}
