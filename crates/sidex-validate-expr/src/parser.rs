//! Recursive descent parser for validation expressions.

use std::iter::Peekable;
use std::vec;

use crate::Error;
use crate::ast::CmpOp;
use crate::ast::Expr;
use crate::ast::Literal;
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
        let first = self.primary()?;
        let mut operands = vec![first];
        let mut ops = Vec::new();
        while let Some(op) = self.eat_cmp_op() {
            ops.push(op);
            operands.push(self.primary()?);
        }
        if ops.is_empty() {
            Ok(operands.remove(0))
        } else {
            Ok(Expr::Compare { operands, ops })
        }
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        match self.tokens.next() {
            Some(Token::Underscore) => self.member_chain(),
            Some(Token::Number(number)) => Ok(Expr::Lit(Literal::Number(number))),
            Some(Token::String(string)) => Ok(Expr::Lit(Literal::String(string))),
            Some(Token::Ident(name)) if self.eat(&Token::LParen) => self.call(name),
            Some(Token::Ident(name)) => {
                Err(Error::new(format!(
                    "Bare identifier `{name}` is not a valid expression. \
                 Did you mean to call a function (e.g., `{name}(_)`)?"
                )))
            }
            Some(_) => Err(Error::new("Expected `_`, a literal, or a function call.")),
            None => Err(Error::new("Expected an expression, found end of input.")),
        }
    }

    /// Parses the members after a placeholder.
    fn member_chain(&mut self) -> Result<Expr, Error> {
        let mut path = Vec::new();
        while self.eat(&Token::Dot) {
            match self.tokens.next() {
                Some(Token::Ident(name)) => path.push(name),
                Some(_) => return Err(Error::new("Expected an identifier after `.`.")),
                None => return Err(Error::new("Expected field name after `.`.")),
            }
        }
        if path.is_empty() {
            Ok(Expr::Underscore)
        } else {
            Ok(Expr::Member { path })
        }
    }

    /// Parses the arguments of a call after its opening parenthesis.
    fn call(&mut self, name: String) -> Result<Expr, Error> {
        let mut args = Vec::new();
        if !self.eat(&Token::RParen) {
            args.push(self.primary()?);
            while self.eat(&Token::Comma) {
                args.push(self.primary()?);
            }
            match self.tokens.next() {
                Some(Token::RParen) => {}
                Some(_) => return Err(Error::new("Expected `)`.")),
                None => return Err(Error::new("Expected `)`, found end of input.")),
            }
        }
        Ok(Expr::Call { name, args })
    }

    /// Consumes `token` if it is the next token.
    fn eat(&mut self, token: &Token) -> bool {
        self.tokens.next_if_eq(token).is_some()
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
        let number = |text: &str| Expr::Lit(Literal::Number(text.to_owned()));
        let string = |text: &str| Expr::Lit(Literal::String(text.to_owned()));
        let member = |path: &[&str]| {
            Expr::Member {
                path: path.iter().copied().map(str::to_owned).collect(),
            }
        };
        for (source, expr) in [
            ("_", Expr::Underscore),
            ("_.user.email", member(&["user", "email"])),
            (
                "0 <= _ < 100",
                Expr::Compare {
                    operands: vec![number("0"), Expr::Underscore, number("100")],
                    ops: vec![CmpOp::Le, CmpOp::Lt],
                },
            ),
            (
                "_.min <= _.max",
                Expr::Compare {
                    operands: vec![member(&["min"]), member(&["max"])],
                    ops: vec![CmpOp::Le],
                },
            ),
            (
                r#"matches(_, "^[A-Z]+$")"#,
                Expr::Call {
                    name: "matches".to_owned(),
                    args: vec![Expr::Underscore, string("^[A-Z]+$")],
                },
            ),
            (
                "now()",
                Expr::Call {
                    name: "now".to_owned(),
                    args: Vec::new(),
                },
            ),
        ] {
            assert_eq!(parse(source).unwrap(), expr, "{source}");
        }
    }

    /// Syntax errors name what the parser expected.
    #[test]
    fn rejects_invalid_syntax() {
        for (source, message) in [
            ("", "Expected an expression, found end of input."),
            ("_ <=", "Expected an expression, found end of input."),
            ("<= 5", "Expected `_`, a literal, or a function call."),
            ("_ <= 5 6", "Unexpected trailing token."),
            ("_.", "Expected field name after `.`."),
            ("_.5", "Expected an identifier after `.`."),
            ("f(_", "Expected `)`, found end of input."),
            ("f(_ 5", "Expected `)`."),
        ] {
            assert_eq!(parse(source).unwrap_err().to_string(), message, "{source}");
        }
        let error = parse("foo").unwrap_err().to_string();
        assert!(error.starts_with("Bare identifier `foo`"), "{error}");
    }
}
