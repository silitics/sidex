//! Expression language of Sidex's `#[validate({ ... })]` attribute.
//!
//! The compiler captures the text between the braces without interpreting it.
//! [`parse`] turns this text into an [`Expr`], which code generators lower to
//! their target.
//!
//! ## Grammar
//!
//! ```text
//! expr     = operand (cmp_op operand)+
//!          | "matches" "(" value "," string ")"
//! operand  = value | number | string
//! value    = "_" ("." ident)*
//! cmp_op   = "<" | "<=" | "==" | "!=" | ">=" | ">"
//! ```
//!
//! The placeholder `_` denotes the validated value and `_.size` its number of
//! characters, bytes, items, or entries. The pattern of `matches` has the syntax
//! of the `regex` crate.
//!
//! There are no logical operators because multiple `#[validate]` attributes
//! accumulate.

#![forbid(unsafe_code)]

mod ast;
mod error;
mod lexer;
mod parser;

pub use crate::ast::CmpOp;
pub use crate::ast::Expr;
pub use crate::ast::Operand;
pub use crate::error::Error;
pub use crate::parser::parse;
