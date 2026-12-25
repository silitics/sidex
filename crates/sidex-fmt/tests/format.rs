//! Tests that format schemas.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use sidex_diagnostics::DiagnosticCtx;
use sidex_fmt::FormatOptions;
use sidex_ir as ir;
use sidex_syntax::ast;

/// Formats `text` and checks that formatting the result does not change it.
fn format_with(text: &str, options: &FormatOptions) -> String {
    let formatted = sidex_fmt::format(text, options).unwrap();
    let reformatted = sidex_fmt::format(&formatted, options).unwrap();
    assert_eq!(formatted, reformatted);
    formatted
}

fn format(text: &str) -> String {
    format_with(text, &FormatOptions::default())
}

/// Records have a field per line and canonical spacing.
#[test]
fn record() {
    insta::assert_snapshot!(format(
        "
record Person{
id?:idx,
first_name:Map<string,[ u8 ]> }
"
    ));
}

/// Variants have a case per line.
#[test]
fn variant() {
    insta::assert_snapshot!(format(
        "
variant Either<L,R> {
None,Left:L,
Right:R,
}
"
    ));
}

/// Definitions without members stay on consecutive lines.
#[test]
fn single_line_definitions() {
    insta::assert_snapshot!(format(
        "
alias Foo : ::core::builtins::idx
wrapper Bar:[string:u8]
opaque Baz
record Empty {
}
"
    ));
}

/// Short lists of attribute arguments are on a single line.
#[test]
fn short_attributes() {
    insta::assert_snapshot!(format(
        "
#[json( rename_all=\"camelCase\" , )]
record Foo {
    #[json(rename=\"x\")] #[inline]
    a: string,
}
"
    ));
}

/// Lists of attribute arguments are broken up from the outside until they fit.
#[test]
fn long_attributes() {
    insta::assert_snapshot!(format(
        "
#[rust(derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ExtraTrait))]
#[rust(type = \"a\", derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ExtraTrait, Other))]
record VeryLong {
    a: int,
}
"
    ));
}

/// Tokens in attributes keep their spacing up to its length because it can matter to
/// plugins.
#[test]
fn attribute_tokens() {
    insta::assert_snapshot!(format(
        r#"
#[validate({ 1  <=  _.size<=254 })]
#[demo({ !a::b::<c>(-x) && 1 . 5 ? ? }, tags = [ "a","b"
])]
wrapper Slug: string
"#
    ));
}

/// Attributes of the schema are between its documentation and the imports.
#[test]
fn schema_attributes() {
    let text = "//! Documentation.

// A comment.
#![demo(a = 1)]
#![demo]
// Another comment.

import a::B
";
    assert_eq!(format(text), text);
}

/// Comments after an empty block are kept even if there are blank lines in the block.
#[test]
fn empty_blocks() {
    assert_eq!(
        format("record A {\n\n} // a\nvariant B {\n\n\n} // b\n"),
        "record A {} // a\nvariant B {} // b\n"
    );
}

/// Escape sequences in strings are preserved.
#[test]
fn string_escapes() {
    let text = r#"#[validate({ matches(_, "[^\\s]+ \"hi\"") })]
wrapper Quoted: string
"#;
    assert_eq!(format(text), text);
}

/// Imports are flattened, sorted, and grouped by bundle.
#[test]
fn imports() {
    insta::assert_snapshot!(format(
        "
import b::B
import ::core::attrs::Deprecated
import ::other::{Foo, a::*}
import other::Bar
import a::A
import ::core::builtins::{uuid, date}
"
    ));
}

/// Excluded imports are removed, but their comments are not.
#[test]
fn excluded_imports() {
    let options = FormatOptions {
        excluded_imports: ["a::B".to_owned(), "a::D".to_owned()].into(),
        ..FormatOptions::default()
    };
    insta::assert_snapshot!(format_with(
        "
// First comment.
import a::B // Second comment.
import a::{C, D}
",
        &options,
    ));
}

/// Comments keep their position relative to the definitions, documentation, attributes,
/// and members around them.
#[test]
fn comments() {
    insta::assert_snapshot!(format(
        "
// Before the schema documentation.
//! Schema documentation.
// After the schema documentation.

// Before imports.

// Before the second import.
import b
import a // After the first import.

// Before a record.
/// Documentation.
// After the documentation.
#[attr]
// After the attribute.
record Foo { // At the start of the block.

    // Before a section.

    /// Field documentation.
    // Before a field.
    a: int, // At the end of a field.
    b: int


    // At the end of the block.

} // At the end of the record.
opaque Bar
// Without blank line before.
opaque Baz
record Empty {
    // In an empty block.
}

/* At the end
     of the schema. */
"
    ));
}

/// Comments inside of lines move to the line before instead of being deleted.
#[test]
fn comments_inside_lines() {
    insta::assert_snapshot!(format(
        "
import /* 1 */ a::{ // 2
    b, /* 3 */
    c
}
alias /* 4 */ A /* 5 */ : string
record /* 6 */ B /* 7 */ {
    a /* 8 */ : /* 9 */ string /* 10 */,
    #[json(
        // 11
        rename = \"x\",
    )]
    b: string,
}
"
    ));
}

/// Schemas with syntax errors are not formatted because parts would be missing.
#[test]
fn syntax_error() {
    let error = sidex_fmt::format("record A { b }", &FormatOptions::default()).unwrap_err();
    assert_eq!(error.report().diagnostics().count(), 1);
}

/// Comments between any two tokens are kept and do not affect the rest of the schema.
#[test]
fn comments_everywhere() {
    let text = r#"//! Documentation.
#![demo]
import a::{ B, c::* }
import ::d
/// Documentation.
#[demo(a = 1, b(c, "d"), { x <= 1 }, [ 1, 2 ])]
record Foo< A, B > {
    /// Documentation.
    a?: Map< A, [ B ] >,
    #[demo] b: [ ::c::D : u8 ],
}
#[demo] variant Bar { A: string, B, }
wrapper Baz: [ string: Foo< u8, [ u8 ] > ]
alias A< T > : ::b::C< T >
opaque D
"#;
    // Comments move tokens to other lines, and the last item of a list on multiple lines
    // is followed by a comma.
    let tokens = |text: &str| text.replace(|c: char| c.is_whitespace() || c == ',', "");
    let expected = tokens(&format(text));
    let mut line_start = 0;
    for (idx, c) in text.char_indices() {
        if c == '\n' {
            line_start = idx + 1;
        }
        let is_doc = text[line_start..].trim_start().starts_with("//");
        if !c.is_whitespace() || (is_doc && c != '\n') {
            continue;
        }
        let (before, after) = text.split_at(idx + 1);
        for comment in ["/*@*/", "//@\n"] {
            let formatted = format(&format!("{before}{comment}{after}"));
            assert_eq!(
                formatted.matches(comment.trim_end()).count(),
                1,
                "{formatted}"
            );
            assert_eq!(tokens(&formatted.replacen(comment, "", 1)), expected);
        }
    }
}

/// Formatting the standard library changes neither its meaning nor its comments.
#[test]
fn standard_library() {
    let mut paths = Vec::new();
    collect_schemas(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib"),
        &mut paths,
    );
    assert!(!paths.is_empty());
    for path in paths {
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(summary(&text), summary(&format(&text)), "{path:?}");
    }
}

fn collect_schemas(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_schemas(&path, paths);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "sidex")
        {
            paths.push(path);
        }
    }
}

/// What formatting should preserve: The imports, the comments, and the text of
/// definitions without whitespace and commas.
fn summary(text: &str) -> Vec<String> {
    let ctx = DiagnosticCtx::new();
    let parsed = ctx.exec(|| sidex_syntax::parse(ir::SourceIdx::from(0), text));
    let mut imports = Vec::new();
    let mut parts = Vec::new();
    for item in &parsed.schema.items {
        match item {
            ast::Item::Import(import) => {
                imports.extend(import.paths().iter().map(ToString::to_string));
            }
            ast::Item::Def(def) => {
                let chars = text.chars().skip(def.span.start);
                let chars = chars.take(def.span.end - def.span.start);
                parts.push(chars.filter(|c| !c.is_whitespace() && *c != ',').collect());
            }
        }
    }
    imports.sort();
    let comments = parsed.trivia.iter().map(|trivia| trivia.kind.to_string());
    parts.extend(comments.filter(|comment| !comment.is_empty()));
    parts.extend(imports);
    parts
}
