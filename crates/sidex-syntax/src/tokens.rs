//! Tokens of Sidex schemas.
//!
//! The syntax tree contains tokens where plugins define the syntax, for instance, in
//! `#[validate({ 1 <= _.size })]`.

use std::fmt;
use std::sync::Arc;

use sidex_ir as ir;

/// A token.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Token {
    /// The kind of the token.
    pub kind: TokenKind,
    /// The span of the token.
    pub span: ir::Span,
    /// Whether the token and the next one are punctuation with nothing between them.
    ///
    /// This is how to tell operators like `::` and `<=`, which consist of two tokens,
    /// from separate punctuation.
    pub is_joined: bool,
}

/// A kind of [`Token`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// An opening delimiter.
    Open(Delimiter),
    /// A closing delimiter.
    Close(Delimiter),
    /// A punctuation character.
    Punctuation(Punctuation),
    /// A literal.
    Literal(Literal),
    /// An identifier.
    ///
    /// Keywords are identifiers because only their position makes them keywords.
    Identifier(Arc<str>),
    /// A line of documentation with the text after the marker.
    Doc(DocKind, Arc<str>),
}

/// Formats the token as in the source.
impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(delimiter) => write!(f, "{}", delimiter.open()),
            Self::Close(delimiter) => write!(f, "{}", delimiter.close()),
            Self::Punctuation(punctuation) => write!(f, "{}", punctuation.as_char()),
            Self::Literal(literal) => literal.fmt(f),
            Self::Identifier(name) => f.write_str(name),
            Self::Doc(DocKind::Inner, text) => write!(f, "//!{text}"),
            Self::Doc(DocKind::Outer, text) => write!(f, "///{text}"),
        }
    }
}

/// A pair of delimiters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delimiter {
    /// `(` and `)`.
    Parenthesis,
    /// `[` and `]`.
    Bracket,
    /// `{` and `}`.
    Brace,
}

impl Delimiter {
    /// The opening character.
    pub fn open(self) -> char {
        match self {
            Self::Parenthesis => '(',
            Self::Bracket => '[',
            Self::Brace => '{',
        }
    }

    /// The closing character.
    pub fn close(self) -> char {
        match self {
            Self::Parenthesis => ')',
            Self::Bracket => ']',
            Self::Brace => '}',
        }
    }
}

/// A punctuation character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the names describe the characters")]
pub enum Punctuation {
    Plus,
    Minus,
    Percent,
    Slash,
    Asterisk,
    Hash,
    Dot,
    Comma,
    Semicolon,
    Dollar,
    Colon,
    Equals,
    Circumflex,
    Ampersand,
    ExclamationMark,
    QuestionMark,
    AngleOpen,
    AngleClose,
}

impl Punctuation {
    /// The punctuation for the given character, if there is one.
    pub fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '+' => Self::Plus,
            '-' => Self::Minus,
            '%' => Self::Percent,
            '/' => Self::Slash,
            '*' => Self::Asterisk,
            '#' => Self::Hash,
            '.' => Self::Dot,
            ',' => Self::Comma,
            ';' => Self::Semicolon,
            '$' => Self::Dollar,
            ':' => Self::Colon,
            '=' => Self::Equals,
            '^' => Self::Circumflex,
            '&' => Self::Ampersand,
            '!' => Self::ExclamationMark,
            '?' => Self::QuestionMark,
            '<' => Self::AngleOpen,
            '>' => Self::AngleClose,
            _ => return None,
        })
    }

    /// The character.
    pub fn as_char(self) -> char {
        match self {
            Self::Plus => '+',
            Self::Minus => '-',
            Self::Percent => '%',
            Self::Slash => '/',
            Self::Asterisk => '*',
            Self::Hash => '#',
            Self::Dot => '.',
            Self::Comma => ',',
            Self::Semicolon => ';',
            Self::Dollar => '$',
            Self::Colon => ':',
            Self::Equals => '=',
            Self::Circumflex => '^',
            Self::Ampersand => '&',
            Self::ExclamationMark => '!',
            Self::QuestionMark => '?',
            Self::AngleOpen => '<',
            Self::AngleClose => '>',
        }
    }
}

/// A literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Literal {
    /// A decimal number as written in the source.
    Number(Arc<str>),
    /// The value of a string, where all escape sequences are resolved.
    String(Arc<str>),
    /// `true` or `false`.
    Boolean(bool),
}

/// Formats the literal as in the source.
impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => f.write_str(number),
            Self::String(value) => {
                let escaped = value.replace('\\', r"\\").replace('"', r#"\""#);
                write!(f, "\"{escaped}\"")
            }
            Self::Boolean(value) => value.fmt(f),
        }
    }
}

/// The position of documentation relative to the documented item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    /// `//!` documents the enclosing schema.
    Inner,
    /// `///` documents the following item.
    Outer,
}
