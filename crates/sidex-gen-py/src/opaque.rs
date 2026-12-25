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
use crate::syntax::def_name;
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
pub(crate) fn generate(ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
    let name = def_name(def);
    Ok(match opaque_type(ctx.cfg.opaque_lowering, def)? {
        OpaqueType::Subclass(base) => {
            let docstring = docstring(ctx.unit, def)?;
            quote!(
                r#"


                class @name(@base):
                    @(@docstring)*
                    @@classmethod
                    def __get_pydantic_core_schema__(cls, source_type: type, handler: pydantic.GetCoreSchemaHandler) -> pydantic_core.CoreSchema:
                        return handler(@base)
                "#
            )
        }
        OpaqueType::Alias(aliased) => {
            let docs = doc_comment(ctx.unit, def)?;
            quote!(
                r#"


                @(@docs)*
                type @name = @aliased
                "#
            )
        }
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
///
/// The type admits any JSON value if the definition does not declare a type.
fn opaque_type(lowering: OpaqueLowering, def: &ir::Def) -> Result<OpaqueType> {
    if lowering == OpaqueLowering::Native
        && let Some(typ) = py_opaque_type_attrs(def)?.typ
    {
        return Ok(OpaqueType::Subclass(typ));
    }
    let types = match sidex_attrs_json::opaque_type_attrs(def)?.typ {
        Some(union) => union.types.into_iter().collect(),
        None => vec![JsonType::Any],
    };
    if let [JsonType::String | JsonType::Number] = types[..] {
        return Ok(OpaqueType::Subclass(json_type(types[0]).to_owned()));
    }
    let types = types.into_iter().map(json_type).collect::<Vec<_>>();
    Ok(OpaqueType::Alias(types.join(" | ")))
}

/// The Python type for a JSON type.
fn json_type(typ: JsonType) -> &'static str {
    match typ {
        JsonType::String => "str",
        JsonType::Number => "float",
        JsonType::Boolean => "_sidex.Bool",
        JsonType::Object => "dict[str, pydantic.JsonValue]",
        JsonType::Array => "list[pydantic.JsonValue]",
        JsonType::Null => "None",
        JsonType::Any => "pydantic.JsonValue",
    }
}
