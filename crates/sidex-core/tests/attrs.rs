//! Tests for attributes that are parsed according to the attribute schema of a plugin.

use sidex::formats::json;
use sidex_core::ir;
use sidex_testing::compile_schemas;
use sidex_testing::compile_text;
use sidex_testing::messages;

/// Attributes of the same plugin are merged into one value.
#[test]
fn attributes_are_merged() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record)]
        record Demo { greeting?: string, enabled?: bool, verbose?: bool, level?: f64 }
    "#;
    let attrs = r#"#[demo(greeting = "hi", level = 1.5)] #[demo(enabled = false, verbose)]"#;
    assert_eq!(
        parse(schema, attrs),
        r#"{"enabled":false,"greeting":"hi","level":1.5,"verbose":true}"#
    );
}

/// Only one value of an argument could have an effect.
#[test]
fn repeated_arguments() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record)]
        record Demo { name?: string, #[attr(name = "expr")] tokens?: ::core::attrs::Tokens }
    "#;
    for (attrs, name) in [
        (r#"#[demo(name = "a", name = "b")]"#, "name"),
        (r#"#[demo(name = "a")] #[demo(name = "b")]"#, "name"),
        ("#[demo({ a }, { b })]", "expr"),
    ] {
        let message = format!("The argument `{name}` occurs more than once.");
        assert_error(schema, attrs, &message);
    }
}

/// The argument `repeated` of a schema keeps the attributes separate.
#[test]
fn repeated_attributes_are_separate() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record, repeated)]
        record Demo { name: string }
    "#;
    assert_eq!(
        parse(schema, r#"#[demo(name = "a")] #[demo(name = "b")]"#),
        r#"[{"name":"a"},{"name":"b"}]"#
    );
}

/// Arguments that are records have arguments themselves.
#[test]
fn nested_records() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record)]
        record Demo { pub?: Visibility }
        record Visibility { isCrate?: bool }
    "#;
    assert_eq!(parse(schema, "#[demo(pub)]"), r#"{"pub":{}}"#);
    assert_eq!(
        parse(schema, "#[demo(pub(isCrate))]"),
        r#"{"pub":{"isCrate":true}}"#
    );
}

/// The names of cases are case-insensitive.
#[test]
fn variants() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record)]
        record Demo { mode?: Mode }
        variant Mode { Fast, Slow, Custom: string }
    "#;
    assert_eq!(parse(schema, "#[demo(mode = slow)]"), r#"{"mode":"Slow"}"#);
    assert_error(
        schema,
        "#[demo(mode = medium)]",
        "`Mode` has no case `medium`, but only: Fast, Slow, Custom.",
    );
    assert_error(
        schema,
        "#[demo(mode = custom)]",
        "Attributes do not support `custom` because it has a payload.",
    );
}

/// The items of string sequences can have any syntax.
#[test]
fn string_sequences() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record)]
        record Demo {
            derive?: [string],
            #[attr(string_literals)]
            names?: [string],
        }
    "#;
    assert_eq!(
        parse(
            schema,
            "#[demo(derive(Clone, Debug))] #[demo(derive(serde(transparent)))]"
        ),
        r#"{"derive":["Clone","Debug","serde(transparent)"]}"#
    );
    assert_eq!(
        parse(schema, r#"#[demo(names("a", "b"))]"#),
        r#"{"names":["a","b"]}"#
    );
    assert_error(schema, "#[demo(names(a))]", "Expected a string literal.");
}

/// Values between braces are arbitrary tokens. They do not require the name of the first
/// argument with this type.
#[test]
fn tokens() {
    let schema = r#"
        import ::core::attrs::Tokens
        #[attrs(plugin = "demo", target = record)]
        record Demo { name?: string, expr?: Tokens, all?: [Tokens] }
    "#;
    for attr in [
        "#[demo(expr = { 0 <= _ < 10 })]",
        "#[demo({ 0 <= _ < 10 })]",
    ] {
        let value = parse(schema, attr);
        assert!(value.contains(r#""text":"0 <= _ < 10""#), "{value}");
    }
    let value = parse(schema, "#[demo(all = { a })] #[demo(all = { b })]");
    assert!(value.contains(r#""text":"a""#), "{value}");
    assert!(value.contains(r#""text":"b""#), "{value}");
}

/// References to types are resolved like the types of fields.
#[test]
fn type_references() {
    let outputs = "record Empty {}";
    for (import, path) in [
        ("import outputs::Empty", "Empty"),
        ("import outputs::*", "Empty"),
        ("import outputs", "outputs::Empty"),
    ] {
        let users =
            format!(r#"{import} #[request(name = "Delete", response = {path})] record R {{}}"#);
        let (compiled, report) = compile_schemas(&[("outputs", outputs), ("users", &users)]);
        assert_eq!(messages(&report), [""; 0], "{users}");
        let request = json::to_string(&compiled.def("R").typed_attrs["request"]).unwrap();
        let mut defs = compiled.ir.defs.iter();
        let empty = defs.position(|def| def.name.as_str() == "Empty").unwrap();
        assert!(request.contains(&format!(r#""def":{empty}"#)), "{request}");
    }

    let users = r#"#[request(name = "Delete", response = Empty)] record R {}"#;
    let (_, report) = compile_schemas(&[("outputs", outputs), ("users", users)]);
    assert_eq!(messages(&report), ["Cannot find `Empty` in this schema."]);
}

/// Attributes of plugins without a schema are kept, but not parsed.
#[test]
fn unknown_plugins() {
    let (compiled, report) = compile_text(r#"#[unknown(a = "b")] record R {}"#);
    assert_eq!(messages(&report), [""; 0]);
    assert_eq!(compiled.def("R").attrs.len(), 1);
    assert!(compiled.def("R").typed_attrs.is_empty());
}

/// Schemas have attributes at the start.
#[test]
fn schema_attributes() {
    let (compiled, report) = compile_text(r#"#![unstable(note = "New.")] record R {}"#);
    assert_eq!(messages(&report), [""; 0]);
    let schema = &compiled.ir[compiled.def("R").schema];
    assert_eq!(schema.attrs.len(), 1);
    let unstable = json::to_string(&schema.typed_attrs["unstable"]).unwrap();
    assert_eq!(unstable, r#"{"note":"New."}"#);
}

/// Attributes that have no effect on an item are reported.
#[test]
fn unsupported_targets() {
    for (text, message) in [
        (
            r#"#[json(rename_all = "none")] alias A: string"#,
            "`json` does not apply to aliases.",
        ),
        (
            "variant V { #[validate({ _ > 0 })] A: u8 }",
            "`validate` does not apply to cases.",
        ),
        (
            "#![group(name = \"a\")]",
            "`group` does not apply to schemas.",
        ),
    ] {
        let (_, report) = compile_text(text);
        assert_eq!(messages(&report), [message], "{text}");
    }
}

/// Values must have the type of the argument, and required arguments must exist.
#[test]
fn invalid_values() {
    let schema = r#"
        #[attrs(plugin = "demo", target = record)]
        record Demo { name: string, on?: bool, level?: u8, any?: json }
    "#;
    for (attrs, message) in [
        ("#[demo]", "The argument `name` is missing."),
        ("#[demo()]", "The argument `name` is missing."),
        ("#[demo(name = 3)]", "Expected a string, `name = value`."),
        ("#[demo(name)]", "Expected a string, `name = value`."),
        (
            r#"#[demo(name = a, on = "yes")]"#,
            "Expected `true` or `false`, `name = value`.",
        ),
        (
            "#[demo(name = a, level)]",
            "Expected a number, `name = value`.",
        ),
        (
            "#[demo = 1]",
            "Expected arguments between parentheses, not `demo = 1`.",
        ),
    ] {
        assert_error(schema, attrs, message);
    }
    assert_eq!(
        parse(schema, "#[demo(name = a, any = 1)]"),
        r#"{"any":1,"name":"a"}"#
    );
}

/// Diagnostics point at the argument that is invalid, not at the entire definition.
#[test]
fn errors_have_a_location() {
    let text = r#"#[json(tag = "kind", rename_all(a))] variant V {}"#;
    let (_, report) = compile_text(text);
    let diagnostics: Vec<_> = report.diagnostics().collect();
    let [diagnostic] = diagnostics[..] else {
        panic!("expected one diagnostic, got {diagnostics:?}");
    };
    let span = diagnostic.span().unwrap();
    let chars = text.chars().skip(span.start).take(span.end - span.start);
    assert_eq!(chars.collect::<String>(), "rename_all(a)");
}

/// Attribute schemas need a plugin and a known target.
#[test]
fn invalid_attribute_schemas() {
    for (args, message) in [
        (
            "target = record",
            "`#[attrs(…)]` requires the argument `plugin = \"…\"`.",
        ),
        (
            r#"plugin = "demo""#,
            "`#[attrs(…)]` requires the argument `target = …`.",
        ),
        (
            r#"plugin = "demo", target = planet"#,
            "Unknown target `planet` of an attribute schema.",
        ),
    ] {
        assert_error(&format!("#[attrs({args})] record Demo {{}}"), "", message);
    }
}

/// Parses `attrs` with a `schema` for the plugin `demo` and returns the value as JSON.
#[track_caller]
fn parse(schema: &str, attrs: &str) -> String {
    let (compiled, report) = compile_text(&format!("{schema} {attrs} record Target {{}}"));
    assert_eq!(messages(&report), [""; 0]);
    let target: &ir::Def = compiled.def("Target");
    json::to_string(&target.typed_attrs["demo"]).unwrap()
}

#[track_caller]
fn assert_error(schema: &str, attrs: &str, message: &str) {
    let (_, report) = compile_text(&format!("{schema} {attrs} record Target {{}}"));
    assert_eq!(messages(&report), [message]);
}
