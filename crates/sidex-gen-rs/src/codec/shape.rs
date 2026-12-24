//! Metadata that shapes of types, fields, and cases have in common.

use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;
use sidex_attrs_api::Stability;
use sidex_gen::ir;

/// Generates the builder calls for documentation, raw attributes, and
/// stability.
pub(crate) fn builders(
    docs: Option<&ir::Docs>,
    attrs: &[ir::Attr],
    stability: &Stability,
) -> TokenStream {
    let mut builders = TokenStream::new();
    if let Some(docs) = docs {
        let docs = docs.as_str();
        builders.extend(quote! { .with_docs(#docs) });
    }
    if !attrs.is_empty() {
        let attrs = attrs.iter().map(attr);
        builders.extend(quote! { .with_attrs(&[#(#attrs),*]) });
    }
    if !stability.is_empty() {
        let stability = self::stability(stability);
        builders.extend(quote! { .with_stability(#stability) });
    }
    builders
}

/// Generates the `Stability` of a shape.
fn stability(stability: &Stability) -> TokenStream {
    let Stability {
        deprecated,
        unstable,
        since,
    } = stability;
    let since = since.as_ref().map(|since| {
        let version = &since.version;
        quote! { .since(#version) }
    });
    let deprecated = deprecated.as_ref().map(|deprecated| {
        let setters = setters([
            ("since", &deprecated.since),
            ("remove_in", &deprecated.remove_in),
            ("note", &deprecated.note),
        ]);
        quote! { .deprecated(::sidex::shape::stability::Deprecated::new() #setters) }
    });
    let unstable = unstable.as_ref().map(|unstable| {
        let setters = setters([
            ("feature", &unstable.feature),
            ("note", &unstable.note),
            ("issue", &unstable.issue),
        ]);
        quote! { .unstable(::sidex::shape::stability::Unstable::new() #setters) }
    });
    quote! { ::sidex::shape::stability::Stability::new() #since #deprecated #unstable }
}

/// Generates calls of the named setters that have a value.
fn setters<const N: usize>(setters: [(&str, &Option<String>); N]) -> TokenStream {
    setters
        .into_iter()
        .filter_map(|(name, value)| {
            let value = value.as_ref()?;
            let setter = format_ident!("{name}");
            Some(quote! { .#setter(#value) })
        })
        .collect()
}

/// Generates a raw attribute.
fn attr(attr: &ir::Attr) -> TokenStream {
    match &attr.kind {
        ir::AttrKind::Path(path) => quote! { ::sidex::shape::Attr::Path(#path) },
        ir::AttrKind::List(list) => {
            let path = &list.path;
            let args = list.args.iter().map(self::attr);
            quote! { ::sidex::shape::Attr::List { path: #path, args: &[#(#args),*] } }
        }
        ir::AttrKind::Assign(assign) => {
            let path = &assign.path;
            let value = attr_value(&assign.value);
            quote! { ::sidex::shape::Attr::Assign { path: #path, value: #value } }
        }
        ir::AttrKind::Value(value) => {
            let value = attr_value(value);
            quote! { ::sidex::shape::Attr::Value(#value) }
        }
    }
}

/// Generates the value of a raw attribute.
fn attr_value(value: &ir::AttrValue) -> TokenStream {
    match value {
        ir::AttrValue::Bool(value) => quote! { ::sidex::shape::AttrValue::Bool(#value) },
        ir::AttrValue::Number(value) => quote! { ::sidex::shape::AttrValue::Number(#value) },
        ir::AttrValue::String(value) => quote! { ::sidex::shape::AttrValue::String(#value) },
        ir::AttrValue::Path(value) => quote! { ::sidex::shape::AttrValue::Path(#value) },
        ir::AttrValue::Tokens(tokens) => {
            let text = &tokens.text;
            quote! { ::sidex::shape::AttrValue::Tokens(#text) }
        }
    }
}
