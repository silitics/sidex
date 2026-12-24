//! Lexer for validation expressions.
//!
//! The intermediate representation contains expressions as text, so that
//! generators can parse them without the schema.

use crate::Error;
use crate::ast::CmpOp;

/// A token of a validation expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// The placeholder `_`.
    Underscore,
    /// An identifier other than `_`.
    Ident(String),
    /// A number as in the source, but without leading zeros.
    Number(String),
    /// A string with its escapes resolved.
    String(String),
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// A comparison operator.
    Cmp(CmpOp),
}

/// Splits `input` into tokens, dropping whitespace.
pub fn lex(input: &str) -> Result<Vec<Token>, Error> {
    let mut lexer = Lexer { rest: input };
    let mut tokens = Vec::new();
    while let Some(token) = lexer.next_token()? {
        tokens.push(token);
    }
    Ok(tokens)
}

struct Lexer<'src> {
    /// The input that has not been consumed yet.
    rest: &'src str,
}

impl<'src> Lexer<'src> {
    fn next_token(&mut self) -> Result<Option<Token>, Error> {
        self.eat_while(char::is_whitespace);
        let Some(ch) = self.peek() else {
            return Ok(None);
        };
        if ch.is_ascii_digit() || (ch == '-' && self.rest[1..].starts_with(is_digit)) {
            return Ok(Some(self.number()));
        }
        if is_ident_char(ch) {
            return Ok(Some(self.ident()));
        }
        self.bump(ch);
        let token = match ch {
            '"' => self.string()?,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            '.' => Token::Dot,
            '<' if self.eat('=') => Token::Cmp(CmpOp::Le),
            '<' => Token::Cmp(CmpOp::Lt),
            '>' if self.eat('=') => Token::Cmp(CmpOp::Ge),
            '>' => Token::Cmp(CmpOp::Gt),
            '=' if self.eat('=') => Token::Cmp(CmpOp::Eq),
            '=' => return Err(Error::new("Expected `==` (single `=` is not valid).")),
            '!' if self.eat('=') => Token::Cmp(CmpOp::Ne),
            '!' => return Err(Error::new("Expected `!=`.")),
            _ => return Err(Error::new(format!("Unexpected character `{ch}`."))),
        };
        Ok(Some(token))
    }

    /// Consumes a number, whose first character may be a sign.
    fn number(&mut self) -> Token {
        let sign = if self.eat('-') { "-" } else { "" };
        while self.rest[1..].starts_with(is_digit) && self.eat('0') {}
        let start = self.rest;
        self.eat_while(is_digit);
        if let Some(fraction) = self.rest.strip_prefix('.')
            && fraction.starts_with(is_digit)
        {
            self.bump('.');
            self.eat_while(is_digit);
        }
        let digits = &start[..start.len() - self.rest.len()];
        Token::Number(format!("{sign}{digits}"))
    }

    /// Consumes an identifier or the placeholder.
    fn ident(&mut self) -> Token {
        match self.eat_while(is_ident_char) {
            "_" => Token::Underscore,
            ident => Token::Ident(ident.to_owned()),
        }
    }

    /// Consumes a string after its opening quote.
    ///
    /// Only `\"` and `\\` are escapes. Other backslashes belong to the string
    /// because patterns interpret them.
    fn string(&mut self) -> Result<Token, Error> {
        let mut value = String::new();
        loop {
            let Some(ch) = self.peek() else {
                return Err(Error::new("Unterminated string literal."));
            };
            self.bump(ch);
            match ch {
                '"' => return Ok(Token::String(value)),
                '\\' if self.eat('"') => value.push('"'),
                '\\' if self.eat('\\') => value.push('\\'),
                _ => value.push(ch),
            }
        }
    }

    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    /// Consumes `ch`, which is the next character.
    fn bump(&mut self, ch: char) {
        self.rest = &self.rest[ch.len_utf8()..];
    }

    /// Consumes `ch` if it is the next character.
    fn eat(&mut self, ch: char) -> bool {
        let matches = self.rest.starts_with(ch);
        if matches {
            self.bump(ch);
        }
        matches
    }

    /// Consumes and returns the longest prefix of matching characters.
    fn eat_while(&mut self, matches: impl Fn(char) -> bool) -> &'src str {
        let end = self.rest.find(|ch| !matches(ch)).unwrap_or(self.rest.len());
        let (prefix, rest) = self.rest.split_at(end);
        self.rest = rest;
        prefix
    }
}

/// Whether `ch` can occur in identifiers, which are the same as in schemas.
fn is_ident_char(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

fn is_digit(ch: char) -> bool {
    ch.is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers include their sign and fraction, but neither a trailing dot nor leading
    /// zeros.
    #[test]
    fn lexes_numbers() {
        let number = |text: &str| Token::Number(text.to_owned());
        assert_eq!(lex("-5 3.14").unwrap(), [number("-5"), number("3.14")]);
        assert_eq!(lex("1.").unwrap(), [number("1"), Token::Dot]);
        assert_eq!(
            lex("007 -00.50 0").unwrap(),
            [number("7"), number("-0.50"), number("0")]
        );
    }

    /// Strings resolve quotes and backslashes, and keep other escapes.
    #[test]
    fn lexes_string_escapes() {
        assert_eq!(
            lex(r#""a\"b\\c\d""#).unwrap(),
            [Token::String(r#"a"b\c\d"#.to_owned())]
        );
    }

    /// Operators consist of the longest matching characters.
    #[test]
    fn lexes_operators() {
        let ops = [
            CmpOp::Lt,
            CmpOp::Le,
            CmpOp::Eq,
            CmpOp::Ne,
            CmpOp::Ge,
            CmpOp::Gt,
        ];
        for op in ops {
            assert_eq!(lex(op.as_str()).unwrap(), [Token::Cmp(op)]);
        }
    }

    /// Invalid input is reported with its cause.
    #[test]
    fn rejects_invalid_input() {
        for (input, message) in [
            ("_ = 5", "Expected `==` (single `=` is not valid)."),
            ("!_", "Expected `!=`."),
            ("\"abc", "Unterminated string literal."),
            ("_ & 5", "Unexpected character `&`."),
            ("- 5", "Unexpected character `-`."),
        ] {
            assert_eq!(lex(input).unwrap_err().to_string(), message);
        }
    }
}
