//! Tests for the lints.

use sidex_core::Program;
use sidex_core::bundle::Manifest;
use sidex_core::diagnostics::DiagnosticCtx;
use sidex_core::ir;
use sidex_core::lints;

/// Imports are used if a type or the attributes of any item refer to them.
#[test]
fn unused_imports() {
    let text = "#![demo(typ = InSchemaAttr)]
        import a::{InSchemaAttr, InAttr, InType, Unused, T, b}
        import a::*
        #[demo(typ = InAttr)]
        record Demo<T> { a: [InType], b: ::b::Type, c: T }";
    let metadata = ir::Metadata::new("demo".to_owned(), "0.1.0".to_owned());
    let mut program = Program::new();
    let bundle = DiagnosticCtx::new()
        .exec(|| program.insert_bundle(Manifest::new(metadata), &[("main", text), ("a", "")]));
    let unused = lints::unused_imports(&program, bundle);
    let paths: Vec<_> = unused.iter().map(|import| import.path.as_str()).collect();
    assert_eq!(paths, ["a::Unused", "a::T", "a::b"]);
}
