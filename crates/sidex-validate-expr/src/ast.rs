//! Abstract syntax of validation expressions.

use std::fmt;

/// A validation expression.
///
/// The [`Display`][fmt::Display] implementation renders canonical source text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expr {
    /// A chained comparison `a <= b < c` with one more operand than operators
    /// and at least one operator.
    Compare {
        /// The operands.
        operands: Vec<Operand>,
        /// The operators between the operands.
        ops: Vec<CmpOp>,
    },
    /// A call `matches(<operand>, "<pattern>")`, which holds if the operand
    /// contains a match of the pattern.
    Matches {
        /// The placeholder or a member.
        operand: Operand,
        /// The pattern in the syntax of the `regex` crate.
        pattern: String,
    },
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compare { operands, ops } => {
                operands[0].fmt(f)?;
                for (op, operand) in ops.iter().zip(&operands[1..]) {
                    write!(f, " {op} {operand}")?;
                }
                Ok(())
            }
            Self::Matches { operand, pattern } => write!(f, "matches({operand}, {pattern:?})"),
        }
    }
}

/// An operand of an expression.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Operand {
    /// The placeholder `_` for the validated value.
    Value,
    /// A member access `_.<a>.<b>` with at least one name.
    Member(Vec<String>),
    /// A finite number as in the source, but without leading zeros. This avoids
    /// lossy conversions.
    Number(String),
    /// A string with its escapes resolved.
    String(String),
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Value => f.write_str("_"),
            Self::Member(path) => write!(f, "_.{}", path.join(".")),
            Self::Number(number) => f.write_str(number),
            Self::String(string) => write!(f, "{string:?}"),
        }
    }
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
