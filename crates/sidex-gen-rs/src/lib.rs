#![doc = include_str!("../README.md")]
//!
//! [`RustGenerator`] writes a single `mod.rs` with one module per schema. It
//! lowers each definition to a Rust type described by the [`model`], for which
//! [`plugins`] generate code. The plugin [`plugins::types::Types`] is always
//! active. It generates the type itself and the traits of the `sidex` runtime
//! crate. The bundle's [`Config`] enables other plugins by name, and
//! [`RustGenerator::with_plugin`] adds custom ones.

mod codec;
pub mod config;
pub mod context;
mod group_traits;
mod lower;
pub mod model;
pub mod plugins;

use std::sync::Arc;

use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_rust::rust_ident;
use sidex_attrs_rust::rustdoc_text;
use sidex_gen::Generator;
use sidex_gen::Job;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::config::Config;
use crate::context::BundleCtx;
use crate::context::SchemaCtx;
use crate::plugins::Plugin;

/// Implements [`Generator`] for Rust.
#[derive(Clone)]
pub struct RustGenerator {
    plugins: Vec<Arc<dyn Plugin + Sync>>,
}

impl RustGenerator {
    /// Creates a generator for types and their runtime traits.
    pub fn new() -> Self {
        Self {
            plugins: vec![Arc::new(plugins::types::Types)],
        }
    }

    /// Adds a plugin that is active independently of the configuration.
    pub fn with_plugin(mut self, plugin: Arc<dyn Plugin + Sync>) -> Self {
        self.plugins.push(plugin);
        self
    }

    /// Returns the code of a bundle.
    pub fn generate_bundle(
        &self,
        config: &Config,
        unit: &ir::Ir,
        bundle: ir::BundleIdx,
    ) -> Result<TokenStream> {
        let mut plugins = self.plugins.clone();
        for name in &config.plugins {
            let plugin = plugins::get(name).ok_or_else(|| {
                Box::new(Diagnostic::error(format!("Unknown Rust plugin `{name}`.")))
            })?;
            plugins.push(plugin);
        }
        let bundle_ctx = BundleCtx {
            cfg: config,
            unit,
            bundle_idx: bundle,
            bundle: &unit[bundle],
        };
        let preamble = collect(&plugins, |plugin| plugin.visit_bundle(&bundle_ctx))?;
        let mut schemas = unit.schemas_of(bundle).collect::<Vec<_>>();
        schemas.sort_by_key(|(_, schema)| &schema.name);
        let schemas = schemas
            .into_iter()
            .map(|(schema_idx, schema)| {
                let ctx = SchemaCtx {
                    bundle_ctx: bundle_ctx.clone(),
                    schema_idx,
                    schema,
                };
                generate_schema(&ctx, &plugins)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(quote! {
            #preamble
            #(#schemas)*
        })
    }
}

impl Default for RustGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl Generator for RustGenerator {
    fn generate(&self, job: Job) -> Result<()> {
        let config = job.parse_config::<Config>("rust")?;
        let code = self.generate_bundle(&config, job.unit, job.bundle)?;
        job.write_file(
            "mod.rs",
            &format!("/* GENERATED WITH SIDEX. DO NOT MODIFY! */\n\n{code}"),
        )
    }
}

/// Generates the module of a schema.
fn generate_schema(ctx: &SchemaCtx, plugins: &[Arc<dyn Plugin + Sync>]) -> Result<TokenStream> {
    let name = rust_ident(&ctx.schema.name)?;
    let docs = rustdoc_text(ctx.schema.docs.as_deref().unwrap_or_default());
    let preamble = collect(plugins, |plugin| plugin.visit_schema(ctx))?;
    let defs = ctx
        .bundle_ctx
        .unit
        .defs_of(ctx.schema_idx)
        .map(|(_, def)| {
            let ty = lower::lower_def(ctx, def)?;
            collect(plugins, |plugin| plugin.visit_def(ctx, &ty))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(quote! {
        pub mod #name {
            #![doc = #docs]
            // Generated code may not use every definition, and its mechanical
            // style is of no interest to Clippy. All other lints stay enabled
            // because they indicate bugs in the generator. Code implementing
            // deprecated items has to use them.
            #![allow(
                clippy::all,
                clippy::pedantic,
                clippy::nursery,
                clippy::cargo,
                dead_code,
                deprecated,
            )]

            #preamble
            #(#defs)*
        }
    })
}

/// Concatenates the code that the plugins contribute.
fn collect(
    plugins: &[Arc<dyn Plugin + Sync>],
    visit: impl Fn(&dyn Plugin) -> Result<TokenStream>,
) -> Result<TokenStream> {
    plugins.iter().map(|plugin| visit(&**plugin)).collect()
}
