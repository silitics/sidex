//! Generic parameters of generated types and their implementations.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use quote::quote;

use super::DefGenerator;
use crate::context::runtime;

impl DefGenerator<'_, '_> {
    /// Generic parameters of the type's definition.
    ///
    /// Types that borrow require their type variables to be decodable, so that
    /// derived implementations get the bounds that sequences and maps need.
    pub(crate) fn decl_generics(&self) -> TokenStream {
        if self.borrows {
            let bounds = self
                .vars
                .iter()
                .map(|(var, keyed)| self.base_bounds(var, *keyed));
            quote! { <'a, #(#bounds),*> }
        } else {
            self.type_args()
        }
    }

    /// Generic arguments of the type.
    pub(crate) fn type_args(&self) -> TokenStream {
        let vars = self.vars.iter().map(|(var, _)| var);
        if self.borrows {
            quote! { <'a, #(#vars),*> }
        } else if self.vars.is_empty() {
            quote! {}
        } else {
            quote! { <#(#vars),*> }
        }
    }

    /// The type with its own generic parameters as arguments.
    pub(crate) fn self_ty(&self) -> TokenStream {
        let ident = &self.ident;
        let args = self.type_args();
        quote! { #ident #args }
    }

    /// Generic parameters of the implementation of `Decode`.
    pub(crate) fn decode_generics(&self) -> TokenStream {
        let rt = runtime();
        let bounds = self.vars.iter().map(|(var, keyed)| {
            if self.borrows {
                self.base_bounds(var, *keyed)
            } else {
                quote! { #var: #rt::Decode<'a> }
            }
        });
        quote! { <'a, #(#bounds),*> }
    }

    /// Generic parameters of the implementation of `Encode`.
    pub(crate) fn encode_generics(&self) -> TokenStream {
        let rt = runtime();
        if self.borrows {
            let bounds = self.vars.iter().map(|(var, keyed)| {
                let base = self.base_bounds(var, *keyed);
                quote! { #base + #rt::Encode }
            });
            quote! { <'a, #(#bounds),*> }
        } else if self.vars.is_empty() {
            quote! {}
        } else {
            let bounds = self
                .vars
                .iter()
                .map(|(var, _)| quote! { #var: #rt::Encode });
            quote! { <#(#bounds),*> }
        }
    }

    /// Generic parameters of the implementation of `MapKey`.
    pub(crate) fn key_generics(&self) -> TokenStream {
        let rt = runtime();
        let bounds = self.vars.iter().map(|(var, keyed)| {
            if self.borrows {
                let base = self.base_bounds(var, *keyed);
                quote! { #base + #rt::MapKey<'a> }
            } else {
                quote! { #var: #rt::MapKey<'a> }
            }
        });
        quote! { <'a, #(#bounds),*> }
    }

    /// Bounds of a type variable of a type that borrows.
    fn base_bounds(&self, var: &Ident, keyed: bool) -> TokenStream {
        let rt = runtime();
        let key = keyed.then(|| quote! { + #rt::MapKey<'a> });
        quote! { #var: #rt::Decode<'a> + ::core::clone::Clone #key }
    }
}
