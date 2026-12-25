//! Parts of a source without meaning to the compiler.

use std::fmt;
use std::sync::Arc;

/// A comment or a blank line.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Trivia {
    /// The kind of trivia.
    pub kind: TriviaKind,
    /// The position where the trivia starts.
    pub start: usize,
    /// Whether something else precedes the trivia on the same line.
    pub is_trailing: bool,
}

/// A kind of [`Trivia`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TriviaKind {
    /// A comment `//…` with the text after the marker.
    LineComment(Arc<str>),
    /// A comment `/*…*/` with the text between the markers.
    BlockComment(Arc<str>),
    /// One or more blank lines in a row.
    BlankLine,
}

impl fmt::Display for TriviaKind {
    /// Formats comments as in the source and blank lines as nothing.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LineComment(text) => write!(f, "//{text}"),
            Self::BlockComment(text) => write!(f, "/*{text}*/"),
            Self::BlankLine => Ok(()),
        }
    }
}
