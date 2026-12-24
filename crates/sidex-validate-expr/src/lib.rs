//! Expression language of Sidex's `#[validate({ ... })]` attribute.
//!
//! The compiler captures the text between the braces without interpreting it.
//! [`parse`] turns this text into an [`Expr`], which code generators lower to
//! their target. [`Expr::check`] rejects expressions that parse but cannot be
//! evaluated.
//!
//! ## Grammar
//!
//! ```text
//! expr     = primary (cmp_op primary)*
//! primary  = "_" ("." ident)*
//!          | number
//!          | string
//!          | call
//! call     = ident "(" [primary ("," primary)*] ")"
//! cmp_op   = "<" | "<=" | "==" | "!=" | ">=" | ">"
//! ```
//!
//! The placeholder `_` denotes the validated value and `_.size` its number of
//! characters, bytes, items, or entries. The only function that generators
//! support is `matches(_, "<pattern>")`.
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
pub use crate::ast::Literal;
pub use crate::error::Error;
pub use crate::parser::parse;
