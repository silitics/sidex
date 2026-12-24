//! Abstract syntax of validation expressions.

use std::fmt;

use regex::Regex;

use crate::Error;

/// A validation expression.
///
/// The [`Display`][fmt::Display] implementation renders canonical source text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expr {
    /// The placeholder `_` for the validated value.
    Underscore,
    /// A member access `_.<a>.<b>` with at least one segment.
    Member { path: Vec<String> },
    /// A literal.
    Lit(Literal),
    /// A function call `name(arg, ...)`.
    Call { name: String, args: Vec<Expr> },
    /// A chained comparison `a <= b < c` with one more operand than operators
    /// and at least one operator.
    Compare {
        operands: Vec<Expr>,
        ops: Vec<CmpOp>,
    },
}

impl Expr {
    /// Checks that the pattern of a `matches` call is a valid regular
    /// expression.
    ///
    /// The `regex` crate defines which patterns are valid on every target. It
    /// rejects features such as lookaround, whose support differs by target.
    pub fn check(&self) -> Result<(), Error> {
        let Expr::Call { name, args } = self else {
            return Ok(());
        };
        if name == "matches"
            && let [_, Expr::Lit(Literal::String(pattern))] = args.as_slice()
            && let Err(error) = Regex::new(pattern)
        {
            return Err(Error::new(format!(
                "Invalid regex pattern `{pattern}`: {error}"
            )));
        }
        Ok(())
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Underscore => f.write_str("_"),
            Expr::Member { path } => write!(f, "_.{}", path.join(".")),
            Expr::Lit(Literal::Number(number)) => f.write_str(number),
            Expr::Lit(Literal::String(string)) => write!(f, "{string:?}"),
            Expr::Call { name, args } => {
                write!(f, "{name}(")?;
                for (idx, arg) in args.iter().enumerate() {
                    if idx != 0 {
                        f.write_str(", ")?;
                    }
                    arg.fmt(f)?;
                }
                f.write_str(")")
            }
            Expr::Compare { operands, ops } => {
                operands[0].fmt(f)?;
                for (op, operand) in ops.iter().zip(&operands[1..]) {
                    write!(f, " {op} {operand}")?;
                }
                Ok(())
            }
        }
    }
}

/// A literal in an expression.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Literal {
    /// A number in the spelling of the source, which avoids lossy conversions.
    Number(String),
    /// A string with its escapes resolved.
    String(String),
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CmpOp {
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `>=`
    Ge,
    /// `>`
    Gt,
}

impl CmpOp {
    /// Source text of the operator.
    pub fn as_str(self) -> &'static str {
        match self {
            CmpOp::Lt => "<",
            CmpOp::Le => "<=",
            CmpOp::Eq => "==",
            CmpOp::Ne => "!=",
            CmpOp::Ge => ">=",
            CmpOp::Gt => ">",
        }
    }

    /// The operator that holds if and only if this one holds with its operands
    /// swapped.
    pub fn flip(self) -> Self {
        match self {
            CmpOp::Lt => CmpOp::Gt,
            CmpOp::Le => CmpOp::Ge,
            CmpOp::Eq => CmpOp::Eq,
            CmpOp::Ne => CmpOp::Ne,
            CmpOp::Ge => CmpOp::Le,
            CmpOp::Gt => CmpOp::Lt,
        }
    }
}

impl fmt::Display for CmpOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use crate::parse;

    /// Only patterns that the `regex` crate supports pass the check.
    #[test]
    fn check_rejects_unsupported_patterns() {
        for (source, valid) in [
            (r#"matches(_, "^[A-Z]+$")"#, true),
            (r#"matches(_, "^[A-Z+$")"#, false),
            (r#"matches(_, "(?=lookahead)")"#, false),
            ("0 <= _", true),
        ] {
            let result = parse(source).unwrap().check();
            assert_eq!(result.is_ok(), valid, "{source}: {result:?}");
        }
    }

    /// Rendering normalizes whitespace and preserves everything else.
    #[test]
    fn display_renders_canonical_source() {
        for (source, canonical) in [
            ("0<=_ <  100", "0 <= _ < 100"),
            ("_ . min != _.max", "_.min != _.max"),
            (
                r#"matches( _.code,"a\"b\\d" )"#,
                r#"matches(_.code, "a\"b\\d")"#,
            ),
        ] {
            assert_eq!(parse(source).unwrap().to_string(), canonical);
        }
    }
}
