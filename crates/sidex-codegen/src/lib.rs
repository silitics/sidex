//! Templates for generating code in languages where indentation matters.
//!
//! [`quote!`] turns a template into a [`Code`] fragment. A variable `@name` stands
//! for the Rust variable `name`, which must implement [`ToCode`]. All lines of its
//! value start at the column of the variable:
//!
//! ```
//! use sidex_codegen::quote;
//!
//! let name = "norm";
//! let body = "square = x * x + y * y\nreturn math.sqrt(square)";
//! let code = quote!(
//!     r#"
//!     def @name(x, y):
//!         @body
//!     "#
//! );
//! assert_eq!(
//!     code.to_string(),
//!     "def norm(x, y):\n    square = x * x + y * y\n    return math.sqrt(square)",
//! );
//! ```
//!
//! An iteration `@(…)` repeats its body for the items of the variables in it. If
//! there are several variables, the iteration advances them together. What follows
//! the closing parenthesis up to `+` or `*` separates the repetitions. With `+`,
//! they share a line. With `*`, each one starts a line:
//!
//! ```
//! use sidex_codegen::quote;
//!
//! let names = ["x", "y"];
//! let types = ["int", "str"];
//! let params = quote!("def f(@(@names: @types), +):");
//! assert_eq!(params.to_string(), "def f(x: int, y: str):");
//!
//! let fields = quote!(
//!     r#"
//!     class C:
//!         @(@names: @types)*
//!     "#
//! );
//! assert_eq!(fields.to_string(), "class C:\n    x: int\n    y: str");
//! ```
//!
//! If a `*` iteration without items is alone on a line between two others, the line
//! disappears.
//!
//! `@@` stands for a literal `@`. Templates do not include the line breaks next to
//! their quotes and the indentation common to all lines.

mod code;

pub use code::Code;
pub use code::ToCode;
pub use sidex_codegen_macros::quote;
