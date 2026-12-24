//! Tests that parse schemas.

use std::fs;
use std::path::Path;

use sidex_diagnostics::DiagnosticCtx;
use sidex_ir as ir;
use sidex_syntax::Parsed;
use sidex_syntax::ast;
use sidex_syntax::tokens::TokenKind;

/// Parses `text` and returns the result and the errors as `start..end: message`.
fn parse_with_errors(text: &str) -> (Parsed, Vec<String>) {
    let ctx = DiagnosticCtx::new();
    let parsed = ctx.exec(|| sidex_syntax::parse(ir::SourceIdx::from(0), text));
    let errors = ctx
        .report()
        .diagnostics()
        .map(|diagnostic| {
            let span = diagnostic.span().expect("errors should have a span");
            format!("{}..{}: {}", span.start, span.end, diagnostic.message())
        })
        .collect();
    (parsed, errors)
}

fn parse(text: &str) -> Parsed {
    let (parsed, errors) = parse_with_errors(text);
    assert!(errors.is_empty(), "{errors:?}");
    parsed
}

fn errors(text: &str) -> Vec<String> {
    parse_with_errors(text).1
}

fn defs(parsed: &Parsed) -> Vec<&ast::Def> {
    let defs = parsed.schema.items.iter().filter_map(|item| {
        match item {
            ast::Item::Def(def) => Some(def),
            ast::Item::Import(_) => None,
        }
    });
    defs.collect()
}

fn only_def(parsed: &Parsed) -> &ast::Def {
    let [def] = defs(parsed)[..] else {
        panic!("expected a single definition");
    };
    def
}

/// Every kind of definition is recognized with its name and its type variables.
#[test]
fn definitions() {
    let parsed = parse(
        "alias A: string  opaque B  record C<T> {}  variant D<L, R> { Left: L }  wrapper E: [u8]",
    );
    let summaries = defs(&parsed)
        .iter()
        .map(|def| format!("{} {} {}", def.kind.keyword(), def.name, def.vars.len()))
        .collect::<Vec<_>>();
    assert_eq!(
        summaries,
        [
            "alias A 0",
            "opaque B 0",
            "record C 1",
            "variant D 2",
            "wrapper E 0"
        ]
    );
}

/// Fields have documentation, attributes, a type, and may be optional.
#[test]
fn fields() {
    let parsed = parse(
        "record Person {
            /// The name.
            /// Second line.
            #[json(rename = \"x\")]
            #[inline]
            name?: string,
            age: idx
        }",
    );
    let ast::DefKind::Record(fields) = &only_def(&parsed).kind else {
        panic!("expected a record");
    };
    let [name, age] = &fields[..] else {
        panic!("expected two fields");
    };
    assert_eq!(name.docs.to_string(), "The name.\nSecond line.\n");
    assert_eq!(name.attrs.len(), 2);
    assert!(name.is_optional);
    assert_eq!(age.name.as_str(), "age");
    assert!(!age.is_optional);
}

/// Cases of variants may have a payload.
#[test]
fn cases() {
    let parsed = parse("variant V { Some: string, None, }");
    let ast::DefKind::Variant(cases) = &only_def(&parsed).kind else {
        panic!("expected a variant");
    };
    let payloads = cases
        .iter()
        .map(|case| case.typ.is_some())
        .collect::<Vec<_>>();
    assert_eq!(payloads, [true, false]);
}

/// Types keep their structure, even if `>>` ends two lists of arguments.
#[test]
fn types() {
    for text in [
        "string",
        "::core::builtins::string",
        "[string]",
        "[string: [u8]]",
        "Map<string, Box<Vec<int>>>",
    ] {
        let parsed = parse(&format!("alias A: {text}"));
        let ast::DefKind::Alias(typ) = &only_def(&parsed).kind else {
            panic!("expected an alias");
        };
        assert_eq!(typ.to_string(), text);
    }
}

/// Groups of imports expand to full paths.
#[test]
fn import_paths() {
    let expand = |text| {
        let parsed = parse(text);
        let [ast::Item::Import(import)] = &parsed.schema.items[..] else {
            panic!("expected a single import");
        };
        let paths = import.paths();
        paths.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    assert_eq!(expand("import a::b"), ["a::b"]);
    assert_eq!(expand("import ::a::*"), ["::a::*"]);
    assert_eq!(
        expand("import a::{b::{c, *}, d}"),
        ["a::b::c", "a::b::*", "a::d"]
    );
}

/// Attributes distinguish paths, lists, assignments, and tokens.
#[test]
fn attributes() {
    let parsed = parse("#[validate(inline, message = \"x\", { 1 <= _.size })] opaque A");
    let [attr] = &only_def(&parsed).attrs[..] else {
        panic!("expected a single attribute");
    };
    let ast::AttrKind::List { path, args } = &attr.kind else {
        panic!("expected a list");
    };
    assert_eq!(path.to_string(), "validate");
    let [inline, message, constraint] = &args[..] else {
        panic!("expected three arguments");
    };
    assert!(matches!(inline.kind, ast::AttrKind::Path(_)));
    assert!(matches!(message.kind, ast::AttrKind::Assign { .. }));
    let ast::AttrKind::Tokens(tokens) = &constraint.kind else {
        panic!("expected tokens");
    };
    let tokens = tokens.iter().map(|token| token.kind.to_string());
    assert_eq!(tokens.collect::<Vec<_>>().join(" "), "{ 1 < = _ . size }");
}

/// Escape sequences in strings are resolved, and printing the string restores them.
#[test]
fn string_escapes() {
    let parsed = parse(r#"#["a\"b\\c"] opaque A"#);
    let ast::AttrKind::Tokens(tokens) = &only_def(&parsed).attrs[0].kind else {
        panic!("expected tokens");
    };
    let [token] = &tokens[..] else {
        panic!("expected a single token");
    };
    let TokenKind::Literal(literal) = &token.kind else {
        panic!("expected a literal");
    };
    assert_eq!(literal.to_string(), r#""a\"b\\c""#);
}

/// Spans count characters and cover documentation and attributes.
#[test]
fn spans() {
    let text = "/// ä\n#[b]\nopaque C  opaque D";
    let parsed = parse(text);
    let texts = parsed
        .schema
        .items
        .iter()
        .map(|item| {
            let span = item.span();
            let chars = text.chars().skip(span.start).take(span.end - span.start);
            chars.collect::<String>()
        })
        .collect::<Vec<_>>();
    assert_eq!(texts, ["/// ä\n#[b]\nopaque C", "opaque D"]);
}

/// Comments and blank lines are not part of the tree but remain available.
#[test]
fn trivia() {
    let parsed = parse("// a\n\n\nrecord /* b **/ A {} // c");
    let trivia = parsed
        .trivia
        .iter()
        .map(|trivia| format!("{}: {}", trivia.start, trivia.kind))
        .collect::<Vec<_>>();
    assert_eq!(trivia, ["0: // a", "4: ", "14: /* b **/", "28: // c"]);
}

/// Documentation keeps the indentation that its lines do not have in common.
#[test]
fn docs_indentation() {
    let parsed = parse("/// - a\n///   - b\n///\n///     code \nopaque A");
    assert_eq!(
        defs(&parsed)[0].docs.to_string(),
        "- a\n  - b\n\n    code\n"
    );
}

/// Four or more slashes are a comment. A byte order mark has no meaning.
#[test]
fn separators_and_byte_order_mark() {
    let parsed = parse("\u{feff}//////////\nopaque A\n////");
    assert_eq!(parsed.trivia.len(), 2);
    assert!(defs(&parsed)[0].docs.lines.is_empty());
}

/// Attributes of the schema precede all items.
#[test]
fn schema_attributes() {
    let parsed = parse("//! Docs\n#![a]\n#![b(c)]\n#[d] opaque A");
    assert_eq!(parsed.schema.attrs.len(), 2);
    assert_eq!(defs(&parsed)[0].attrs.len(), 1);
}

/// Nesting is limited instead of overflowing the stack.
#[test]
fn nesting_limit() {
    for (start, open) in [
        ("alias A: ", "["),
        ("alias A: ", "a<"),
        ("#[", "a("),
        ("#[", "a = "),
        ("import ", "a::{"),
    ] {
        let errors = errors(&format!("{start}{}", open.repeat(100_000)));
        assert!(
            errors[0].contains("This is nested too deeply."),
            "{open} {errors:?}"
        );
    }
    let nested = format!("alias A: {}string{}", "[".repeat(100), "]".repeat(100));
    assert_eq!(errors(&nested), [""; 0]);
}

/// Each syntax error is reported once, at the token where it is noticed.
#[test]
fn syntax_errors() {
    let cases = [
        ("foo bar", "0..3: Expected a definition or an import."),
        ("/// doc", "7..7: Expected a definition."),
        (
            "#[a] import b",
            "5..11: Imports cannot have documentation or attributes.",
        ),
        ("record", "6..6: Expected an identifier."),
        ("record A", "8..8: Expected `{`."),
        ("record A {", "10..10: Expected `}`."),
        ("record A { b string }", "13..19: Expected `:`."),
        (
            "record A { b: string c: string }",
            "21..22: Expected `,` or `}`.",
        ),
        ("record A { b: 3 }", "14..15: Expected an identifier."),
        ("alias A: [string", "16..16: Expected `]`."),
        ("alias A: B<string", "17..17: Expected `,` or `>`."),
        ("#[] opaque A", "2..3: Expected an attribute or a value."),
        (
            "#[a = ] opaque A",
            "6..7: Expected an attribute or a value.",
        ),
        ("#[a({ ( })] opaque A", "4..5: Unclosed delimiter."),
        (
            "#[a({ b /// c\n })] opaque A",
            "8..13: Attributes cannot contain documentation.",
        ),
        ("opaque A @", "9..10: Unexpected character '@'."),
        ("opaque A /* b", "9..13: Unclosed block comment."),
        ("#[\"a\n] opaque A", "2..4: Unclosed string literal."),
        (
            r#"#["\n"] opaque A"#,
            r"3..5: Unknown escape sequence `\n`.",
        ),
    ];
    for (text, error) in cases {
        assert_eq!(errors(text), [error], "{text}");
    }
}

/// The parser continues with the next element or item after an error.
#[test]
fn error_recovery() {
    let (parsed, errors) = parse_with_errors(
        "record A { 1: [x, y], b: string }  alias : string  opaque C  record D { e: , f: g }",
    );
    assert_eq!(errors.len(), 3, "{errors:?}");
    let names = defs(&parsed)
        .iter()
        .map(|def| def.name.to_string())
        .collect::<Vec<_>>();
    assert_eq!(names, ["A", "C", "D"]);
    let ast::DefKind::Record(fields) = &defs(&parsed)[0].kind else {
        panic!("expected a record");
    };
    assert_eq!(fields.len(), 1);
}

/// All schemas of the standard library are valid.
#[test]
fn standard_library() {
    fn visit(dir: &Path, count: &mut usize) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(&path, count);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "sidex")
            {
                assert_eq!(
                    errors(&fs::read_to_string(&path).unwrap()),
                    [""; 0],
                    "{path:?}"
                );
                *count += 1;
            }
        }
    }
    let mut count = 0;
    visit(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib"),
        &mut count,
    );
    assert!(count > 0);
}
