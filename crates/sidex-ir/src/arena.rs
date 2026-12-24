//! Access to the flat arenas of an [`Ir`] through typed indexes.

use std::fmt;
use std::ops::Index;
use std::ops::IndexMut;

use crate::Bundle;
use crate::BundleIdx;
use crate::Def;
use crate::DefIdx;
use crate::DefRef;
use crate::Ir;
use crate::Schema;
use crate::SchemaIdx;
use crate::Source;
use crate::SourceIdx;
use crate::TypeVar;
use crate::TypeVarIdx;

impl Ir {
    /// Append a source to the IR and return its index.
    pub fn insert_source(&mut self, text: Option<String>, origin: Option<String>) -> SourceIdx {
        let idx = SourceIdx(self.sources.len());
        self.sources
            .push(Source::new().with_text(text).with_origin(origin));
        idx
    }

    /// Append a bundle to the IR and return its index.
    pub fn insert_bundle(&mut self, bundle: Bundle) -> BundleIdx {
        let idx = BundleIdx(self.bundles.len());
        self.bundles.push(bundle);
        idx
    }

    /// Append a schema to the IR and to its bundle, and return its index.
    pub fn insert_schema(&mut self, schema: Schema) -> SchemaIdx {
        let idx = SchemaIdx(self.schemas.len());
        self[schema.bundle].schemas.push(idx);
        self.schemas.push(schema);
        idx
    }

    /// Append a definition to the IR and to its schema, and return its index.
    pub fn insert_def(&mut self, def: Def) -> DefIdx {
        let idx = DefIdx(self.defs.len());
        self[def.schema].defs.push(idx);
        self.defs.push(def);
        idx
    }

    /// Iterate the schemas belonging to `bundle`, paired with their global indices.
    pub fn schemas_of(&self, bundle: BundleIdx) -> impl Iterator<Item = (SchemaIdx, &Schema)> {
        self[bundle].schemas.iter().map(|&idx| (idx, &self[idx]))
    }

    /// Iterate the definitions belonging to `schema`, paired with their global indices.
    pub fn defs_of(&self, schema: SchemaIdx) -> impl Iterator<Item = (DefIdx, &Def)> {
        self[schema].defs.iter().map(|&idx| (idx, &self[idx]))
    }

    /// Iterate the definitions of all bundles that are not internal to the
    /// compiler.
    pub fn user_defs(&self) -> impl Iterator<Item = &Def> {
        self.defs
            .iter()
            .filter(|def| !self.bundle_of(def).is_internal)
    }

    /// The bundle containing `def`.
    pub fn bundle_of(&self, def: &Def) -> &Bundle {
        &self[self[def.schema].bundle]
    }

    /// The fully qualified path of `def`.
    pub fn def_path<'ir>(&'ir self, def: &'ir Def) -> DefPath<'ir> {
        DefPath {
            bundle: &self.bundle_of(def).metadata.name,
            schema: &self[def.schema].name,
            def: def.name.as_str(),
        }
    }
}

/// A fully qualified definition path, displayed as `::bundle::schema::Def`.
///
/// This is the form in which backend configuration and runtime shapes name
/// definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DefPath<'ir> {
    /// Name of the bundle.
    pub bundle: &'ir str,
    /// Name of the schema.
    pub schema: &'ir str,
    /// Name of the definition.
    pub def: &'ir str,
}

impl fmt::Display for DefPath<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "::{}::{}::{}", self.bundle, self.schema, self.def)
    }
}

/// Implements conversions between an index wrapper and `usize`.
macro_rules! impl_idx {
    ($($idx:ident),*) => {
        $(
            impl From<usize> for $idx {
                fn from(idx: usize) -> Self {
                    Self(idx)
                }
            }

            impl $idx {
                /// Position in the arena.
                pub fn idx(&self) -> usize {
                    self.0
                }
            }
        )*
    };
}

impl_idx!(SourceIdx, BundleIdx, SchemaIdx, DefIdx, TypeVarIdx);

/// Implements indexing of `$container` with `$idx`.
macro_rules! impl_index {
    ($($container:ident[$idx:ident] => $field:ident: $output:ident),* $(,)?) => {
        $(
            impl Index<$idx> for $container {
                type Output = $output;

                fn index(&self, idx: $idx) -> &$output {
                    &self.$field[idx.0]
                }
            }

            impl IndexMut<$idx> for $container {
                fn index_mut(&mut self, idx: $idx) -> &mut $output {
                    &mut self.$field[idx.0]
                }
            }
        )*
    };
}

impl_index! {
    Ir[SourceIdx] => sources: Source,
    Ir[BundleIdx] => bundles: Bundle,
    Ir[SchemaIdx] => schemas: Schema,
    Ir[DefIdx] => defs: Def,
    Def[TypeVarIdx] => vars: TypeVar,
}

impl Index<DefRef> for Ir {
    type Output = Def;

    fn index(&self, def_ref: DefRef) -> &Def {
        &self[def_ref.def]
    }
}

impl IndexMut<DefRef> for Ir {
    fn index_mut(&mut self, def_ref: DefRef) -> &mut Def {
        &mut self[def_ref.def]
    }
}
