//! Implementation of the `quote!` macro of `sidex-codegen`, whose documentation
//! describes the template syntax.
//!
//! [`template`] parses templates and [`expand`] translates them into Rust code
//! that builds a `Code` fragment.

mod expand;
mod template;

use proc_macro::TokenStream;
use syn::LitStr;
use syn::parse_macro_input;

/// Creates a `Code` fragment from a template given as string literal.
#[proc_macro]
pub fn quote(input: TokenStream) -> TokenStream {
    let literal = parse_macro_input!(input as LitStr);
    template::parse(&literal.value())
        .map(|fragments| expand::expand(&fragments, literal.span()))
        .unwrap_or_else(|message| syn::Error::new(literal.span(), message).to_compile_error())
        .into()
}
