//! Lexer for Sidex schemas.
//!
//! [`lex`] splits a source into tokens and trivia. Characters that are neither are
//! reported and skipped.

use std::sync::Arc;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;

use crate::tokens::Delimiter;
use crate::tokens::DocKind;
use crate::tokens::Literal;
use crate::tokens::Punctuation;
use crate::tokens::Token;
use crate::tokens::TokenKind;
use crate::trivia::Trivia;
use crate::trivia::TriviaKind;

/// Result of splitting a source.
pub(crate) struct Lexed {
    pub(crate) tokens: Vec<Token>,
    pub(crate) trivia: Vec<Trivia>,
    /// The position of the end of the source.
    pub(crate) end: usize,
}

/// Splits the `text` of the source `src` into tokens and trivia.
pub(crate) fn lex(src: ir::SourceIdx, text: &str) -> Lexed {
    let chars = text.chars().collect::<Vec<_>>();
    let mut lexer = Lexer {
        src,
        chars: &chars,
        // Some editors add a byte order mark.
        pos: usize::from(text.starts_with('\u{feff}')),
        is_line_start: true,
        tokens: Vec::new(),
        trivia: Vec::new(),
    };
    while let Some(c) = lexer.peek(0) {
        lexer.lex(c);
    }
    Lexed {
        tokens: lexer.tokens,
        trivia: lexer.trivia,
        end: chars.len(),
    }
}

struct Lexer<'src> {
    src: ir::SourceIdx,
    chars: &'src [char],
    pos: usize,
    /// Whether there are only spaces between the start of the line and the position.
    is_line_start: bool,
    tokens: Vec<Token>,
    trivia: Vec<Trivia>,
}

impl Lexer<'_> {
    /// Consumes the token or trivia starting with `c`.
    fn lex(&mut self, c: char) {
        let start = self.pos;
        let kind = match (c, self.peek(1)) {
            _ if c.is_whitespace() => return self.whitespace(),
            ('/', Some('/')) => {
                match self.line_comment() {
                    Some(doc) => doc,
                    None => return,
                }
            }
            ('/', Some('*')) => return self.block_comment(),
            ('"', _) => self.string(),
            ('-', Some(next)) if next.is_ascii_digit() => self.number(),
            _ if c.is_ascii_digit() => self.number(),
            _ if is_identifier_char(c) => self.identifier(),
            _ => {
                self.pos += 1;
                let Some(kind) =
                    delimiter(c).or_else(|| Punctuation::from_char(c).map(TokenKind::Punctuation))
                else {
                    let message = format!("Unexpected character {c:?}.");
                    return self.error(message, "Unexpected character.", start);
                };
                kind
            }
        };
        self.push(kind, start);
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    /// Consumes the characters that `predicate` accepts and returns them.
    fn take_while(&mut self, predicate: impl Fn(char) -> bool) -> String {
        let start = self.pos;
        while self.peek(0).is_some_and(&predicate) {
            self.pos += 1;
        }
        self.chars[start..self.pos].iter().collect()
    }

    /// Adds the token between `start` and the current position.
    fn push(&mut self, kind: TokenKind, start: usize) {
        if let TokenKind::Punctuation(_) = kind
            && let Some(previous) = self.tokens.last_mut()
            && let TokenKind::Punctuation(_) = previous.kind
        {
            previous.is_joined = previous.span.end == start;
        }
        self.tokens.push(Token {
            kind,
            span: ir::Span::new(self.src, start, self.pos),
            is_joined: false,
        });
        self.is_line_start = false;
    }

    /// Adds trivia that starts at `start`.
    fn push_trivia(&mut self, kind: TriviaKind, start: usize) {
        self.trivia.push(Trivia {
            kind,
            start,
            is_trailing: !self.is_line_start,
        });
        self.is_line_start = false;
    }

    /// Reports an error between `start` and the current position.
    fn error(&self, message: impl Into<String>, label: &str, start: usize) {
        let span = ir::Span::new(self.src, start, self.pos);
        Diagnostic::error(message)
            .with_labeled_span(Some(span), label)
            .emit();
    }

    /// Consumes whitespace, of which only blank lines are trivia.
    fn whitespace(&mut self) {
        let start = self.pos;
        let whitespace = self.take_while(char::is_whitespace);
        let newlines = whitespace.matches('\n').count();
        if newlines >= 2 {
            self.push_trivia(TriviaKind::BlankLine, start);
        }
        self.is_line_start |= newlines > 0;
    }

    /// Consumes a comment that spans the rest of the line, which is a token if it is
    /// documentation.
    fn line_comment(&mut self) -> Option<TokenKind> {
        let start = self.pos;
        self.pos += 2;
        let doc_kind = match (self.peek(0), self.peek(1)) {
            // Lines of slashes are separators.
            (Some('/'), Some('/')) => None,
            (Some('/'), _) => Some(DocKind::Outer),
            (Some('!'), _) => Some(DocKind::Inner),
            _ => None,
        };
        if doc_kind.is_some() {
            self.pos += 1;
        }
        let text = Arc::<str>::from(self.take_while(|c| c != '\n'));
        if doc_kind.is_none() {
            self.push_trivia(TriviaKind::LineComment(text.clone()), start);
        }
        doc_kind.map(|kind| TokenKind::Doc(kind, text))
    }

    fn block_comment(&mut self) {
        let start = self.pos;
        self.pos += 2;
        let mut text = String::new();
        loop {
            text += &self.take_while(|c| c != '*');
            if self.peek(1) == Some('/') {
                self.pos += 2;
                break;
            }
            let Some(asterisk) = self.peek(0) else {
                self.error("Unclosed block comment.", "Unclosed block comment.", start);
                break;
            };
            text.push(asterisk);
            self.pos += 1;
        }
        self.push_trivia(TriviaKind::BlockComment(text.into()), start);
    }

    /// Consumes a number with an optional sign and fraction.
    fn number(&mut self) -> TokenKind {
        let start = self.pos;
        self.pos += 1;
        self.take_while(|c| c.is_ascii_digit());
        if self.peek(0) == Some('.') && self.peek(1).is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
            self.take_while(|c| c.is_ascii_digit());
        }
        let number = self.chars[start..self.pos].iter().collect::<String>();
        TokenKind::Literal(Literal::Number(number.into()))
    }

    /// Consumes a string, which must end on the same line.
    fn string(&mut self) -> TokenKind {
        let start = self.pos;
        self.pos += 1;
        let mut value = String::new();
        loop {
            value += &self.take_while(|c| !matches!(c, '"' | '\\' | '\n'));
            match (self.peek(0), self.peek(1)) {
                (Some('"'), _) => {
                    self.pos += 1;
                    break;
                }
                (Some('\\'), Some(escaped)) => {
                    self.pos += 2;
                    if !matches!(escaped, '\\' | '"') {
                        let message = format!("Unknown escape sequence `\\{escaped}`.");
                        self.error(message, "Unknown escape sequence.", self.pos - 2);
                    }
                    value.push(escaped);
                }
                (next, _) => {
                    if next == Some('\\') {
                        self.pos += 1;
                    }
                    self.error(
                        "Unclosed string literal.",
                        "Unclosed string literal.",
                        start,
                    );
                    break;
                }
            }
        }
        TokenKind::Literal(Literal::String(value.into()))
    }

    fn identifier(&mut self) -> TokenKind {
        let name = self.take_while(is_identifier_char);
        match name.as_str() {
            "true" => TokenKind::Literal(Literal::Boolean(true)),
            "false" => TokenKind::Literal(Literal::Boolean(false)),
            _ => TokenKind::Identifier(name.into()),
        }
    }
}

/// Whether `c` can occur in identifiers, which do not start with ASCII digits.
pub(crate) fn is_identifier_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn delimiter(c: char) -> Option<TokenKind> {
    Some(match c {
        '(' => TokenKind::Open(Delimiter::Parenthesis),
        ')' => TokenKind::Close(Delimiter::Parenthesis),
        '[' => TokenKind::Open(Delimiter::Bracket),
        ']' => TokenKind::Close(Delimiter::Bracket),
        '{' => TokenKind::Open(Delimiter::Brace),
        '}' => TokenKind::Close(Delimiter::Brace),
        _ => return None,
    })
}
