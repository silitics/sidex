//! Formatting of attributes.

use std::fmt::Write;

use sidex_syntax::ast;
use sidex_syntax::tokens::Delimiter;
use sidex_syntax::tokens::Punctuation;
use sidex_syntax::tokens::Token;
use sidex_syntax::tokens::TokenKind;

use crate::FormatOptions;
use crate::printer::Printer;

impl Printer<'_> {
    pub(crate) fn attrs(&mut self, attrs: &[ast::Attr]) {
        for attr in attrs {
            self.comments_before(attr.span.end);
            let mut text = "#[".to_owned();
            break_attr(&mut text, attr, self.indent(), self.options);
            text.push(']');
            self.line(text);
        }
    }
}

/// Appends `attr` to `text`, with lists that are too long on multiple lines.
///
/// The `indent` is the number of spaces before the current line, which are not part of
/// `text` in the case of the first line.
fn break_attr(text: &mut String, attr: &ast::Attr, indent: usize, options: &FormatOptions) {
    match &attr.kind {
        ast::AttrKind::Assign { path, value } => {
            text.push_str(&format!("{path} = "));
            break_attr(text, value, indent, options);
        }
        ast::AttrKind::List { path, args } => {
            text.push_str(&format!("{path}("));
            let flat_args = flat_list(args);
            let column = match text.rsplit_once('\n') {
                Some((_, line)) => line.chars().count(),
                None => indent + text.chars().count(),
            };
            if args.is_empty() || column + flat_args.chars().count() <= options.max_width {
                text.push_str(&flat_args);
            } else {
                let arg_indent = indent + options.indent;
                for (idx, arg) in args.iter().enumerate() {
                    text.push_str(if idx == 0 { "\n" } else { ",\n" });
                    text.push_str(&" ".repeat(arg_indent));
                    break_attr(text, arg, arg_indent, options);
                }
                text.push('\n');
                text.push_str(&" ".repeat(indent));
            }
            text.push(')');
        }
        ast::AttrKind::Path(_) | ast::AttrKind::Tokens(_) => text.push_str(&flat_attr(attr)),
    }
}

/// Formats `attr` on a single line.
fn flat_attr(attr: &ast::Attr) -> String {
    match &attr.kind {
        ast::AttrKind::Path(path) => path.to_string(),
        ast::AttrKind::List { path, args } => format!("{path}({})", flat_list(args)),
        ast::AttrKind::Assign { path, value } => format!("{path} = {}", flat_attr(value)),
        ast::AttrKind::Tokens(tokens) => flat_tokens(tokens),
    }
}

fn flat_list(attrs: &[ast::Attr]) -> String {
    attrs.iter().map(flat_attr).collect::<Vec<_>>().join(", ")
}

fn flat_tokens(tokens: &[Token]) -> String {
    let mut text = String::new();
    for (idx, token) in tokens.iter().enumerate() {
        if idx > 0 && is_spaced(&tokens[idx - 1], &token.kind) {
            text.push(' ');
        }
        write!(text, "{}", token.kind).expect("writing to a string should not fail");
    }
    text
}

/// Whether there is a space between two tokens.
fn is_spaced(first: &Token, second: &TokenKind) -> bool {
    use Delimiter::Brace;
    use Punctuation::Comma;
    use Punctuation::Dot;
    use Punctuation::QuestionMark;
    use Punctuation::Semicolon;

    match (&first.kind, second) {
        _ if first.is_joined => false,
        (TokenKind::Punctuation(Dot), _) => false,
        (_, TokenKind::Punctuation(Dot | Comma | Semicolon | QuestionMark)) => false,
        (TokenKind::Open(delimiter), _) | (_, TokenKind::Close(delimiter)) => *delimiter == Brace,
        // Calls and indexing like `matches(_, "a")` and `names[0]`.
        (TokenKind::Identifier(_), TokenKind::Open(delimiter)) => *delimiter == Brace,
        _ => true,
    }
}
