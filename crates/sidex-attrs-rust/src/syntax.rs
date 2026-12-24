//! Rust syntax that all Rust generators emit in the same way.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_api::Stability;
use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;

/// The Rust identifier for `name`, which is raw if the name is a keyword, for
/// instance, `r#type`.
///
/// Fails for names that are not identifiers and for the keywords that cannot be
/// raw identifiers, such as `self`.
pub fn rust_ident(name: &str) -> Result<Ident> {
    if let Ok(ident) = syn::parse_str::<Ident>(name) {
        return Ok(ident);
    }
    if !matches!(name, "self" | "Self" | "super" | "crate" | "_")
        && let Ok(ident) = syn::parse_str::<Ident>(&format!("r#{name}"))
    {
        return Ok(ident);
    }
    Err(Box::new(Diagnostic::error(format!(
        "`{name}` cannot be used as a Rust identifier."
    ))))
}

/// The `#[deprecated]` attribute of an item with the given stability, which is
/// empty unless the item is deprecated.
pub fn deprecated_attr(stability: &Stability) -> TokenStream {
    let Some(deprecated) = &stability.deprecated else {
        return TokenStream::new();
    };
    match (&deprecated.since, &deprecated.note) {
        (Some(since), Some(note)) => quote! { #[deprecated(since = #since, note = #note)] },
        (Some(since), None) => quote! { #[deprecated(since = #since)] },
        (None, Some(note)) => quote! { #[deprecated(note = #note)] },
        (None, None) => quote! { #[deprecated] },
    }
}

#[cfg(test)]
mod tests {
    use super::rust_ident;

    /// Escapes keywords as raw identifiers and rejects names that cannot be
    /// identifiers.
    #[test]
    fn keywords_become_raw_identifiers() {
        assert_eq!(rust_ident("value").unwrap().to_string(), "value");
        assert_eq!(rust_ident("type").unwrap().to_string(), "r#type");
        for name in ["self", "Self", "crate", "super", "_", "display-name"] {
            assert!(rust_ident(name).is_err(), "{name}");
        }
    }
}
