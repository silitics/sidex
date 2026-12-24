//! Parsing of attributes against the attribute schemas of plugins.
//!
//! A plugin declares its attributes with records that have an attribute `#[attrs(…)]`,
//! which names the plugin and the [target](registry::AttrTarget). The [`registry`]
//! collects these records. The [`parser`] turns the attributes of an item into values of
//! these records. The attributes of unknown plugins are ignored.

mod parser;
mod registry;

use sidex_ir as ir;
use sidex_ir::TypedAttrs;

use crate::attrs::parser::AttrParser;
use crate::attrs::registry::AttrTarget;
use crate::attrs::registry::PluginRegistry;
use crate::scope::Scope;

/// Parses all attributes in `ir`, where `scopes` are the scopes of its schemas.
///
/// Errors are reported as diagnostics.
pub(crate) fn parse_attrs(ir: &mut ir::Ir, scopes: &[Scope<'_>]) {
    let registry = PluginRegistry::new(ir);
    let parsed = ir.defs.iter().map(|def| {
        let scope = &scopes[def.schema.idx()];
        parse_def_attrs(def, &AttrParser::new(ir, &registry, scope))
    });
    let parsed = parsed.collect::<Vec<_>>();
    let schemas = ir.schemas.iter().zip(scopes).map(|(schema, scope)| {
        AttrParser::new(ir, &registry, scope).parse(&schema.attrs, AttrTarget::Schema)
    });
    let schemas = schemas.collect::<Vec<_>>();

    for (schema, typed_attrs) in ir.schemas.iter_mut().zip(schemas) {
        schema.typed_attrs = typed_attrs;
    }
    for (def, parsed) in ir.defs.iter_mut().zip(parsed) {
        def.typed_attrs = parsed.def;
        match &mut def.kind {
            ir::DefKind::RecordType(record) => {
                for (field, typed_attrs) in record.fields.iter_mut().zip(parsed.members) {
                    field.typed_attrs = typed_attrs;
                }
            }
            ir::DefKind::VariantType(variant) => {
                for (case, typed_attrs) in variant.variants.iter_mut().zip(parsed.members) {
                    case.typed_attrs = typed_attrs;
                }
            }
            _ => {}
        }
    }
}

/// The parsed attributes of a definition.
struct DefAttrs {
    def: TypedAttrs,
    /// The attributes of the fields or cases.
    members: Vec<TypedAttrs>,
}

fn parse_def_attrs(def: &ir::Def, parser: &AttrParser<'_>) -> DefAttrs {
    let mut members = Vec::new();
    let target = match &def.kind {
        ir::DefKind::TypeAlias(_) => AttrTarget::Alias,
        ir::DefKind::OpaqueType(_) => AttrTarget::Opaque,
        ir::DefKind::RecordType(record) => {
            let fields = record.fields.iter();
            members.extend(fields.map(|field| parser.parse(&field.attrs, AttrTarget::Field)));
            AttrTarget::Record
        }
        ir::DefKind::VariantType(variant) => {
            let cases = variant.variants.iter();
            members.extend(cases.map(|case| parser.parse(&case.attrs, AttrTarget::VariantCase)));
            AttrTarget::Variant
        }
        ir::DefKind::WrapperType(_) => AttrTarget::Wrapper,
    };
    DefAttrs {
        def: parser.parse(&def.attrs, target),
        members,
    }
}
