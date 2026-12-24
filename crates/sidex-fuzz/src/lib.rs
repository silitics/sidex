#![doc = include_str!("../README.md")]
//!
//! # Usage
//!
//! [`lookup_type`] finds a type by its path. [`sample`] generates one value of
//! the type from a seed. For control over the [`Config`] or for several values
//! from the same random [`Source`], use [`generate`].

mod config;
mod height;
mod samples;
mod source;
mod walker;

use sidex_diagnostics::Result;
use sidex_ir as ir;

pub use crate::config::Config;
pub use crate::source::Source;
pub use crate::walker::generate;

/// Generates a value of `typ` from `seed` with the default [`Config`].
pub fn sample(ir: &ir::Ir, typ: &ir::Type, seed: u64) -> Result<serde_json::Value> {
    generate(ir, typ, &mut Source::from_seed(seed), &Config::default())
}

/// Finds the type with the path `bundle::schema::Name`.
///
/// Generic types have no type arguments. The generator treats their type
/// variables as strings.
pub fn lookup_type(ir: &ir::Ir, path: &str) -> Option<ir::Type> {
    ir.defs.iter().enumerate().find_map(|(idx, def)| {
        let def_path = ir.def_path(def);
        let is_match = path
            .splitn(3, "::")
            .eq([def_path.bundle, def_path.schema, def_path.def]);
        is_match.then(|| {
            let bundle = ir[def.schema].bundle;
            let def_ref = ir::DefRef::new(bundle, def.schema, ir::DefIdx::from(idx));
            ir::Type::new(ir::TypeKind::Instance(ir::InstanceType::new(def_ref)))
        })
    })
}
