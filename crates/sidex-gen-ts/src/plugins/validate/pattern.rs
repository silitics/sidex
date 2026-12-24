//! Translation of regular expressions to JavaScript.
//!
//! Patterns have the syntax and the meaning of the Rust crate `regex`. The
//! translated patterns have the same meaning as JavaScript patterns with the
//! flag `u`. The only exceptions are word boundaries, which only consider ASCII
//! characters in JavaScript.

use regex_syntax::ast::AssertionKind;
use regex_syntax::ast::Ast;
use regex_syntax::ast::ClassPerl;
use regex_syntax::ast::ClassPerlKind;
use regex_syntax::ast::ClassSet;
use regex_syntax::ast::ClassSetItem;
use regex_syntax::ast::ClassUnicode;
use regex_syntax::ast::ClassUnicodeKind;
use regex_syntax::ast::GroupKind;
use regex_syntax::ast::Repetition;
use regex_syntax::ast::RepetitionKind;
use regex_syntax::ast::RepetitionRange;
use regex_syntax::ast::parse::Parser;

/// Translates a pattern, or returns why JavaScript does not support it.
pub fn translate(pattern: &str) -> Result<String, String> {
    let ast = Parser::new()
        .parse(pattern)
        .map_err(|error| error.to_string())?;
    let mut output = String::new();
    write_ast(&mut output, &ast)?;
    Ok(output)
}

fn write_ast(output: &mut String, ast: &Ast) -> Result<(), String> {
    match ast {
        Ast::Empty(_) => {}
        Ast::Flags(_) => return Err(unsupported("inline flags")),
        Ast::Literal(literal) => write_literal(output, literal.c, false),
        // The dot excludes more line terminators in JavaScript.
        Ast::Dot(_) => output.push_str(r"[^\n]"),
        Ast::Assertion(assertion) => {
            output.push_str(match assertion.kind {
                AssertionKind::StartLine | AssertionKind::StartText => "^",
                AssertionKind::EndLine | AssertionKind::EndText => "$",
                AssertionKind::WordBoundary => r"\b",
                AssertionKind::NotWordBoundary => r"\B",
                _ => return Err(unsupported("this kind of word boundary")),
            });
        }
        Ast::ClassUnicode(class) => write_unicode_class(output, class)?,
        Ast::ClassPerl(class) => {
            output.push_str(&match (perl_class(class), class.negated) {
                (Some(escape), _) => escape.to_owned(),
                (None, false) => format!("[{WORD}]"),
                (None, true) => format!("[^{WORD}]"),
            });
        }
        Ast::ClassBracketed(class) => {
            output.push_str(if class.negated { "[^" } else { "[" });
            match &class.kind {
                ClassSet::Item(item) => write_class_item(output, item)?,
                ClassSet::BinaryOp(_) => return Err(unsupported("operators in classes")),
            }
            output.push(']');
        }
        Ast::Repetition(repetition) => write_repetition(output, repetition)?,
        Ast::Group(group) => {
            match &group.kind {
                GroupKind::CaptureIndex(_) => output.push('('),
                GroupKind::CaptureName { name, .. } => {
                    output.push_str(&format!("(?<{}>", name.name));
                }
                GroupKind::NonCapturing(flags) if flags.items.is_empty() => output.push_str("(?:"),
                GroupKind::NonCapturing(_) => return Err(unsupported("inline flags")),
            }
            write_ast(output, &group.ast)?;
            output.push(')');
        }
        Ast::Alternation(alternation) => {
            for (idx, ast) in alternation.asts.iter().enumerate() {
                if idx > 0 {
                    output.push('|');
                }
                write_ast(output, ast)?;
            }
        }
        Ast::Concat(concat) => {
            for ast in &concat.asts {
                write_ast(output, ast)?;
            }
        }
    }
    Ok(())
}

fn write_repetition(output: &mut String, repetition: &Repetition) -> Result<(), String> {
    // JavaScript only supports repetitions of characters, classes, and groups.
    let needs_group = matches!(*repetition.ast, Ast::Repetition(_) | Ast::Assertion(_));
    if needs_group {
        output.push_str("(?:");
    }
    write_ast(output, &repetition.ast)?;
    if needs_group {
        output.push(')');
    }
    output.push_str(&match &repetition.op.kind {
        RepetitionKind::ZeroOrOne => "?".to_owned(),
        RepetitionKind::ZeroOrMore => "*".to_owned(),
        RepetitionKind::OneOrMore => "+".to_owned(),
        RepetitionKind::Range(RepetitionRange::Exactly(count)) => format!("{{{count}}}"),
        RepetitionKind::Range(RepetitionRange::AtLeast(min)) => format!("{{{min},}}"),
        RepetitionKind::Range(RepetitionRange::Bounded(min, max)) => format!("{{{min},{max}}}"),
    });
    if !repetition.greedy {
        output.push('?');
    }
    Ok(())
}

/// Characters that `\w` matches, as the content of a class.
const WORD: &str = r"\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}";

/// Writes an item of a class, which is between brackets.
fn write_class_item(output: &mut String, item: &ClassSetItem) -> Result<(), String> {
    match item {
        ClassSetItem::Empty(_) => {}
        ClassSetItem::Literal(literal) => write_literal(output, literal.c, true),
        ClassSetItem::Range(range) => {
            write_literal(output, range.start.c, true);
            output.push('-');
            write_literal(output, range.end.c, true);
        }
        ClassSetItem::Ascii(_) => return Err(unsupported("classes like `[:alpha:]`")),
        ClassSetItem::Unicode(class) => write_unicode_class(output, class)?,
        ClassSetItem::Perl(class) => {
            output.push_str(match (perl_class(class), class.negated) {
                (Some(escape), _) => escape,
                (None, false) => WORD,
                (None, true) => return Err(unsupported(r"`\W` between brackets")),
            });
        }
        ClassSetItem::Bracketed(_) => return Err(unsupported("nested classes")),
        ClassSetItem::Union(union) => {
            for item in &union.items {
                write_class_item(output, item)?;
            }
        }
    }
    Ok(())
}

/// Translates the classes `\d` and `\s`, whose meaning differs in JavaScript.
///
/// Returns `None` for `\w` because there is no escape sequence for it.
fn perl_class(class: &ClassPerl) -> Option<&'static str> {
    match (&class.kind, class.negated) {
        (ClassPerlKind::Digit, false) => Some(r"\p{Nd}"),
        (ClassPerlKind::Digit, true) => Some(r"\P{Nd}"),
        (ClassPerlKind::Space, false) => Some(r"\p{White_Space}"),
        (ClassPerlKind::Space, true) => Some(r"\P{White_Space}"),
        (ClassPerlKind::Word, _) => None,
    }
}

/// Writes a class like `\p{Lu}`.
///
/// Only names of general categories are the same in JavaScript.
fn write_unicode_class(output: &mut String, class: &ClassUnicode) -> Result<(), String> {
    let name = match &class.kind {
        ClassUnicodeKind::OneLetter(name) => name.to_string(),
        ClassUnicodeKind::Named(name) => name.clone(),
        ClassUnicodeKind::NamedValue { .. } => String::new(),
    };
    let is_category = matches!(name.len(), 1 | 2)
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name[1..].chars().all(|c| c.is_ascii_lowercase());
    if !is_category {
        return Err(unsupported(
            r"Unicode classes other than general categories like `\p{Lu}`",
        ));
    }
    let marker = if class.is_negated() { 'P' } else { 'p' };
    output.push_str(&format!(r"\{marker}{{{name}}}"));
    Ok(())
}

/// Writes a character that represents itself.
///
/// Escaping hyphens is only necessary and possible in classes.
fn write_literal(output: &mut String, c: char, is_in_class: bool) {
    if c.is_control() || (c.is_whitespace() && c != ' ') {
        output.push_str(&format!(r"\u{{{:x}}}", u32::from(c)));
        return;
    }
    if r"^$\.*+?()[]{}|".contains(c) || (c == '-' && is_in_class) {
        output.push('\\');
    }
    output.push(c);
}

fn unsupported(what: &str) -> String {
    format!("JavaScript does not support {what} in regular expressions.")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Constructs with a different syntax or meaning in JavaScript are translated.
    #[test]
    fn translates_patterns() {
        for (pattern, translated) in [
            ("^[A-Z]{2}-[0-9]{4}$", "^[A-Z]{2}-[0-9]{4}$"),
            (r"\A(?:a|b)+?\z", "^(?:a|b)+?$"),
            (r"(?P<year>\d{4,})", r"(?<year>\p{Nd}{4,})"),
            (
                r"[\w\-.]*",
                r"[\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}\-\.]*",
            ),
            (r"[^\s\D]", r"[^\p{White_Space}\P{Nd}]"),
            (r".\p{Lu}\PL\x41\@", r"[^\n]\p{Lu}\P{L}A@"),
            ("a{1,2}{3}\n", r"(?:a{1,2}){3}\u{a}"),
        ] {
            assert_eq!(translate(pattern).unwrap(), translated, "{pattern}");
        }
    }

    /// Patterns without an equivalent are rejected.
    #[test]
    fn rejects_unsupported_patterns() {
        for pattern in [
            "(?i)a",
            "(?i:a)",
            "[a&&b]",
            "[a[b]]",
            "[[:alpha:]]",
            r"[\W]",
            r"\p{Greek}",
            r"\p{sc=Greek}",
            r"\b{start}a",
        ] {
            assert!(translate(pattern).is_err(), "{pattern}");
        }
    }
}
