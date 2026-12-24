//! Generation of classes and type aliases for opaque types.

use std::collections::BTreeSet;

use sidex_attrs_json::types::JsonType;
use sidex_attrs_py::opaque_type_attrs as py_opaque_type_attrs;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::config::OpaqueLowering;
use crate::context::SchemaCtx;
use crate::syntax::doc_comment;
use crate::syntax::docstring;

/// Python type of an opaque type.
enum OpaqueType {
    /// A distinct class deriving from the given class.
    Subclass(String),
    /// An alias of the given type expression.
    Alias(String),
}

/// Generates the class or type alias for the opaque type `def`.
///
/// Returns `None` if the definition declares neither a Python nor a JSON type.
pub(crate) fn generate(ctx: &SchemaCtx, def: &ir::Def) -> Result<Option<Code>> {
    let name = def.name.as_str();
    Ok(match opaque_type(ctx.cfg.opaque_lowering, def)? {
        Some(OpaqueType::Subclass(base)) => {
            let docstring = docstring(ctx.unit, def)?;
            Some(quote!(
                r#"


                class @name(@base):
                    @(@docstring)*
                    @@classmethod
                    def __get_pydantic_core_schema__(cls, source_type: type, handler: pydantic.GetCoreSchemaHandler) -> pydantic_core.CoreSchema:
                        return handler(@base)
                "#
            ))
        }
        Some(OpaqueType::Alias(aliased)) => {
            let docs = doc_comment(ctx.unit, def)?;
            Some(quote!(
                r#"


                @(@docs)*
                type @name = @aliased
                "#
            ))
        }
        None => None,
    })
}

/// The modules containing the Python types that the schema's opaque types
/// declare.
pub(crate) fn imported_modules(ctx: &SchemaCtx) -> Result<BTreeSet<String>> {
    let mut modules = BTreeSet::new();
    for def in ctx.defs() {
        if let ir::DefKind::OpaqueType(_) = def.kind
            && let Some(typ) = py_opaque_type_attrs(def)?.typ
            && let Some((module, _)) = typ.rsplit_once('.')
        {
            modules.insert(module.to_owned());
        }
    }
    Ok(modules)
}

/// Determines the Python type of the opaque type `def`.
fn opaque_type(lowering: OpaqueLowering, def: &ir::Def) -> Result<Option<OpaqueType>> {
    if lowering == OpaqueLowering::Native
        && let Some(typ) = py_opaque_type_attrs(def)?.typ
    {
        return Ok(Some(OpaqueType::Subclass(typ)));
    }
    let Some(union) = sidex_attrs_json::opaque_type_attrs(def)?.typ else {
        return Ok(match lowering {
            OpaqueLowering::Native => None,
            OpaqueLowering::Json => Some(json_type(JsonType::Any)),
        });
    };
    let mut types = union.types.into_iter().map(json_type).collect::<Vec<_>>();
    if types.len() == 1 {
        return Ok(types.pop());
    }
    let members = types
        .into_iter()
        .map(|typ| {
            match typ {
                OpaqueType::Subclass(expr) | OpaqueType::Alias(expr) => expr,
            }
        })
        .collect::<Vec<_>>();
    Ok(Some(OpaqueType::Alias(members.join(" | "))))
}

/// The Python type for a JSON type.
fn json_type(typ: JsonType) -> OpaqueType {
    match typ {
        JsonType::String => OpaqueType::Subclass("str".to_owned()),
        JsonType::Number => OpaqueType::Subclass("float".to_owned()),
        // Python does not allow deriving from `bool`.
        JsonType::Boolean => OpaqueType::Subclass("int".to_owned()),
        JsonType::Object => OpaqueType::Alias("dict[str, pydantic.JsonValue]".to_owned()),
        JsonType::Array => OpaqueType::Alias("list[pydantic.JsonValue]".to_owned()),
        JsonType::Null => OpaqueType::Alias("None".to_owned()),
        JsonType::Any => OpaqueType::Alias("pydantic.JsonValue".to_owned()),
    }
}
