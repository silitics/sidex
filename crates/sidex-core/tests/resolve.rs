//! Tests for the resolution of imports and types.

/// Paths can refer to definitions in any order, in other schemas, and in the standard
/// library.
#[test]
fn valid_paths() {
    let main = "import ::core::builtins::uuid
        import other
        import other::*
        record A { id: uuid, later: B, qualified: other::C, unqualified: C }
        record B {}";
    let (_, report) = sidex_testing::compile_schemas(&[("main", main), ("other", "record C {}")]);
    assert_eq!(sidex_testing::messages(&report), [""; 0]);
}

/// Imports of anything that does not exist are errors.
#[test]
fn unresolved_imports() {
    assert_error(
        "import nothing::Thing",
        "Bundle `demo` has no schema `nothing`.",
    );
    assert_error("import ::nothing::Thing", "Unknown bundle `nothing`.");
    assert_error(
        "import ::core::builtins::{uuid, nope}",
        "Schema `builtins` has no definition `nope`.",
    );
    assert_error(
        "import ::core::builtins::uuid::*",
        "Definitions have no members to import with `*`.",
    );
}

/// Types that do not exist or are not types are errors.
#[test]
fn unresolved_types() {
    assert_error(
        "record A { x: Missing }",
        "Cannot find `Missing` in this schema.",
    );
    assert_error(
        "record A { x: [Missing] }",
        "Cannot find `Missing` in this schema.",
    );
    assert_error(
        "import ::core::builtins record A { x: builtins }",
        "`builtins` is a schema, not a type.",
    );
}

/// The manifest must declare the groups that definitions belong to.
#[test]
fn undeclared_groups() {
    assert_error(
        r#"#[group(name = "device")] record A {}"#,
        "Group `device` is not declared in the manifest of bundle `demo`.",
    );
}

#[track_caller]
fn assert_error(text: &str, message: &str) {
    let (_, report) = sidex_testing::compile_text(text);
    assert_eq!(sidex_testing::messages(&report), [message], "{text}");
}
