#![doc = include_str!("../README.md")]
//!
//! [`parse`] turns the text of a schema into an [`ast::Schema`]. It reports errors as
//! diagnostics to the active diagnostic context and recovers from them to report as
//! many as possible. The tree of a schema with errors is incomplete.
//!
//! All positions count characters, not bytes.

pub mod ast;
mod lexer;
mod parser;
pub mod tokens;
mod trivia;

use sidex_ir as ir;

pub use crate::trivia::Trivia;
pub use crate::trivia::TriviaKind;

/// Whether `text` is an identifier, which names definitions, schemas, and bundles.
pub fn is_identifier(text: &str) -> bool {
    !matches!(text, "true" | "false")
        && !text.starts_with(|c: char| c.is_ascii_digit())
        && !text.is_empty()
        && text.chars().all(lexer::is_identifier_char)
}

/// Result of parsing a schema.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Parsed {
    /// The syntax tree.
    pub schema: ast::Schema,
    /// The comments and blank lines, which are not part of the syntax tree, in the
    /// order of the source.
    pub trivia: Vec<Trivia>,
}

/// Parses the `text` of the source `src`.
///
/// # Panics
///
/// Panics if there is no active diagnostic context and the text contains an error.
pub fn parse(src: ir::SourceIdx, text: &str) -> Parsed {
    let lexed = lexer::lex(src, text);
    let schema = parser::parse(src, lexed.tokens, lexed.end);
    Parsed {
        schema,
        trivia: lexed.trivia,
    }
}
