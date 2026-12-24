//! Recursive descent parser for validation expressions.

use std::iter::Peekable;
use std::vec;

use regex::Regex;

use crate::Error;
use crate::ast::CmpOp;
use crate::ast::Expr;
use crate::ast::Operand;
use crate::lexer::Token;
use crate::lexer::lex;

/// Parses the text between the braces of `#[validate({ ... })]`.
pub fn parse(input: &str) -> Result<Expr, Error> {
    let mut parser = Parser {
        tokens: lex(input)?.into_iter().peekable(),
    };
    let expr = parser.expr()?;
    if parser.tokens.next().is_some() {
        return Err(Error::new("Unexpected trailing token."));
    }
    Ok(expr)
}

struct Parser {
    tokens: Peekable<vec::IntoIter<Token>>,
}

impl Parser {
    fn expr(&mut self) -> Result<Expr, Error> {
        if let Some(Token::Ident(name)) = self.tokens.peek() {
            if name != "matches" {
                return Err(Error::new(format!(
                    "Unknown function `{name}`. The only function is `matches(_, \"<pattern>\")`."
                )));
            }
            self.tokens.next();
            return self.matches();
        }
        let mut operands = vec![self.operand()?];
        let mut ops = Vec::new();
        while let Some(op) = self.eat_cmp_op() {
            ops.push(op);
            operands.push(self.operand()?);
        }
        if ops.is_empty() {
            return Err(Error::new("Expected a comparison operator."));
        }
        Ok(Expr::Compare { operands, ops })
    }

    /// Parses the arguments of `matches`.
    fn matches(&mut self) -> Result<Expr, Error> {
        self.expect(&Token::LParen, "(")?;
        let operand = match self.operand()? {
            operand @ (Operand::Value | Operand::Member(_)) => operand,
            Operand::Number(_) | Operand::String(_) => {
                return Err(Error::new("The first argument of `matches` must be `_`."));
            }
        };
        self.expect(&Token::Comma, ",")?;
        let Some(Token::String(pattern)) = self.tokens.next() else {
            return Err(Error::new(
                "The second argument of `matches` must be a string.",
            ));
        };
        // The `regex` crate defines which patterns are valid on every target. It rejects
        // features such as lookaround, whose support differs by target.
        if let Err(error) = Regex::new(&pattern) {
            return Err(Error::new(format!(
                "Invalid regex pattern `{pattern}`: {error}"
            )));
        }
        self.expect(&Token::RParen, ")")?;
        Ok(Expr::Matches { operand, pattern })
    }

    fn operand(&mut self) -> Result<Operand, Error> {
        match self.tokens.next() {
            Some(Token::Underscore) => self.member_chain(),
            Some(Token::Number(number)) => {
                if number.parse().is_ok_and(f64::is_finite) {
                    Ok(Operand::Number(number))
                } else {
                    Err(Error::new("The number is too large."))
                }
            }
            Some(Token::String(string)) => Ok(Operand::String(string)),
            Some(_) => Err(Error::new("Expected `_` or a literal.")),
            None => Err(Error::new("Expected an operand, found end of input.")),
        }
    }

    /// Parses the members after a placeholder.
    fn member_chain(&mut self) -> Result<Operand, Error> {
        let mut path = Vec::new();
        while self.tokens.next_if_eq(&Token::Dot).is_some() {
            let Some(Token::Ident(name)) = self.tokens.next() else {
                return Err(Error::new("Expected a name after `.`."));
            };
            path.push(name);
        }
        Ok(if path.is_empty() {
            Operand::Value
        } else {
            Operand::Member(path)
        })
    }

    /// Consumes the next token, which must be `token`.
    fn expect(&mut self, token: &Token, text: &str) -> Result<(), Error> {
        match self.tokens.next_if_eq(token) {
            Some(_) => Ok(()),
            None => Err(Error::new(format!("Expected `{text}`."))),
        }
    }

    /// Consumes a comparison operator if it is the next token.
    fn eat_cmp_op(&mut self) -> Option<CmpOp> {
        let Some(&Token::Cmp(op)) = self.tokens.peek() else {
            return None;
        };
        self.tokens.next();
        Some(op)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each form of the grammar produces the corresponding expression.
    #[test]
    fn parses_expressions() {
        let number = |text: &str| Operand::Number(text.to_owned());
        let member = |path: &[&str]| {
            let path = path.iter().copied().map(str::to_owned);
            Operand::Member(path.collect())
        };
        for (source, expr) in [
            (
                "0 <= _ < 100",
                Expr::Compare {
                    operands: vec![number("0"), Operand::Value, number("100")],
                    ops: vec![CmpOp::Le, CmpOp::Lt],
                },
            ),
            (
                "_.größe.min == \"a\"",
                Expr::Compare {
                    operands: vec![member(&["größe", "min"]), Operand::String("a".to_owned())],
                    ops: vec![CmpOp::Eq],
                },
            ),
            (
                r#"matches(_.code, "^[A-Z]+$")"#,
                Expr::Matches {
                    operand: member(&["code"]),
                    pattern: "^[A-Z]+$".to_owned(),
                },
            ),
        ] {
            assert_eq!(parse(source).unwrap(), expr, "{source}");
        }
    }

    /// Errors name what is wrong.
    #[test]
    fn rejects_invalid_expressions() {
        for (source, message) in [
            ("", "Expected an operand, found end of input."),
            ("_", "Expected a comparison operator."),
            ("_ <=", "Expected an operand, found end of input."),
            ("<= 5", "Expected `_` or a literal."),
            ("_ <= 5 6", "Unexpected trailing token."),
            ("_ == matches", "Expected `_` or a literal."),
            ("_.", "Expected a name after `.`."),
            ("_.5 < 1", "Expected a name after `.`."),
            (
                "size(_)",
                "Unknown function `size`. The only function is `matches(_, \"<pattern>\")`.",
            ),
            ("matches", "Expected `(`."),
            ("matches(_", "Expected `,`."),
            (
                "matches(5, \"a\")",
                "The first argument of `matches` must be `_`.",
            ),
            (
                "matches(_, 5)",
                "The second argument of `matches` must be a string.",
            ),
            ("matches(_, \"a\"", "Expected `)`."),
            ("matches(_, \"a\") == 1", "Unexpected trailing token."),
        ] {
            assert_eq!(parse(source).unwrap_err().to_string(), message, "{source}");
        }
        let error = parse(&format!("_ < 1{}", "0".repeat(400))).unwrap_err();
        assert_eq!(error.to_string(), "The number is too large.");
    }

    /// Only patterns that the `regex` crate supports are valid.
    #[test]
    fn rejects_invalid_patterns() {
        for pattern in ["^[A-Z+$", "(?=lookahead)"] {
            let error = parse(&format!(r#"matches(_, "{pattern}")"#)).unwrap_err();
            let message = error.to_string();
            assert!(message.starts_with("Invalid regex pattern"), "{message}");
        }
    }
}
