//! Generation of the runtime traits of the `sidex` crate.
//!
//! For every record, variant, and wrapper, [`impl_traits`] implements `Shaped`,
//! `Encode`, and `Decode`. Shapes carry the documentation, raw attributes,
//! stability, validation rules, and JSON representation of a type.

mod record;
mod rules;
mod shape;
mod variant;
mod wrapper;

use proc_macro2::TokenStream;
use quote::quote;
use sidex_gen::diagnostics::Result;

use crate::context::SchemaCtx;
use crate::model::RsType;
use crate::model::RsTypeKind;

/// Generates the implementations of `Shaped`, `Encode`, and `Decode`, unless
/// `ty` is an alias.
pub(crate) fn impl_traits(ctx: &SchemaCtx, ty: &RsType) -> Result<TokenStream> {
    let Codec {
        shape_kind,
        encode,
        decode,
    } = match &ty.kind {
        RsTypeKind::Alias(_) => return Ok(TokenStream::new()),
        RsTypeKind::Wrapper(wrapped) => wrapper::codec(ty, wrapped),
        RsTypeKind::Record(fields) => record::codec(ty, fields)?,
        RsTypeKind::Variant(variant) => variant::codec(ty, variant),
    };

    let path = ctx.bundle_ctx.unit.def_path(ty.def).to_string();
    let mut builders = shape::builders(ty.def.docs.as_ref(), &ty.def.attrs, &ty.stability);
    let vars = &ty.vars;
    if !vars.is_empty() {
        builders.extend(quote! { .with_args(&[#(::sidex::shape::shape_of::<#vars>),*]) });
    }
    builders.extend(rules::builder(&ty.def.typed_attrs)?);

    let params = ty.impl_params(&quote! { ::sidex::Shaped });
    let self_ty = ty.self_ty();
    Ok(quote! {
        #[automatically_derived]
        impl<#params> ::sidex::Shaped for #self_ty {
            const SHAPE: &'static ::sidex::Shape =
                &::sidex::Shape::new(#path, #shape_kind) #builders;
        }

        #encode

        #decode
    })
}

/// The parts of the implementations that depend on the kind of type.
struct Codec {
    /// Expression for the `ShapeKind`.
    shape_kind: TokenStream,
    /// Implementation of `Encode` and the view it needs.
    encode: TokenStream,
    /// Implementation of `Decode`.
    decode: TokenStream,
}

/// Generates the type parameters for implementing `Encode`.
fn encode_params(ty: &RsType) -> TokenStream {
    ty.impl_params(&quote! { ::sidex::Shaped + ::sidex::Encode })
}

/// Generates the type parameters for implementing `Decode`.
fn decode_params(ty: &RsType) -> TokenStream {
    ty.impl_params(&quote! { ::sidex::Shaped + ::sidex::Decode })
}
