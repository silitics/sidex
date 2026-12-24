//! Tests of the code that templates render to.

use sidex_codegen::Code;
use sidex_codegen::quote;

/// Templates lose the common indentation and the line breaks at their ends, but
/// keep blank lines and relative indentation.
#[test]
fn templates_are_dedented() {
    let code = quote!(
        r#"
        first:

            nested
        last
        "#
    );
    assert_eq!(code.to_string(), "first:\n\n    nested\nlast");
}

/// A doubled `@` stands for itself, also next to variables.
#[test]
fn doubled_at_is_literal() {
    let host = "example.com";
    assert_eq!(quote!("mail@@@host").to_string(), "mail@example.com");
}

/// The lines of a value align with the variable, also within a line.
#[test]
fn values_align_with_their_variable() {
    let args = "x: int,\ny: int";
    assert_eq!(
        quote!("def f(@args):").to_string(),
        "def f(x: int,\n      y: int):"
    );
}

/// Indentation of nested fragments adds up.
#[test]
fn nested_fragments_accumulate_indentation() {
    let body = quote!(
        r#"
        if x:
            return 1
        return 2
        "#
    );
    let method = quote!(
        r#"
        def f(x):
            @body
        "#
    );
    let code = quote!(
        r#"
        class C:
            @method
        "#
    );
    assert_eq!(
        code.to_string(),
        "class C:\n    def f(x):\n        if x:\n            return 1\n        return 2"
    );
}

/// Blank lines remain free of indentation, no matter whether they stem from a
/// value or from an empty value.
#[test]
fn blank_lines_have_no_indentation() {
    let empty = "";
    let body = "a\n\nb";
    let code = quote!(
        r#"
        block:
            @body
            @empty
        end
        "#
    );
    assert_eq!(code.to_string(), "block:\n    a\n\n    b\n\nend");
}

/// Separators only occur between items.
#[test]
fn separators_occur_between_items() {
    let items = ["1", "2", "3"];
    let one = ["1"];
    let none: [&str; 0] = [];
    let code = quote!(
        r#"
        [
            @(@items),*
        ]
        [@(@items), +] [@(@one), +] [@(@none), +]
        "#
    );
    assert_eq!(
        code.to_string(),
        "[\n    1,\n    2,\n    3\n]\n[1, 2, 3] [1] []"
    );
}

/// An iteration on its own line does not leave a blank line behind when it is
/// empty, and items ending with a line break do not add one.
#[test]
fn iterations_own_their_line() {
    let items = [Code::from("a"), Code::from("b\n")];
    let none: [&str; 0] = [];
    let code = quote!(
        r#"
        start
        @(@none)*
        @(@items)*
        @(@none)*
        end
        "#
    );
    assert_eq!(code.to_string(), "start\na\nb\nend");
}

/// An iteration on its own line that puts its items on the same line keeps the
/// line break after them.
#[test]
fn inline_iterations_keep_the_line_break() {
    let items = ["a", "b"];
    let code = quote!(
        r#"
        start
        @(@items) +
        end
        "#
    );
    assert_eq!(code.to_string(), "start\na b\nend");
}
