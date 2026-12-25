//! Context of the code being generated.
//!
//! A [`SchemaCtx`] knows under which names a schema's module can refer to
//! definitions. [`SchemaCtx::resolve_type`] turns types of the IR into TypeScript
//! types.

use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::config;
use crate::config::Config;
use crate::type_expr::TypeExpr;
use crate::type_expr::ts_ident;

/// Context of the code generated for a bundle.
#[derive(Clone)]
pub struct BundleCtx<'cx> {
    /// Configuration of the generator.
    pub cfg: &'cx Config,
    /// Unit containing the bundle.
    pub unit: &'cx ir::Ir,
    /// Index of the bundle.
    pub bundle_idx: ir::BundleIdx,
    /// The bundle.
    pub bundle: &'cx ir::Bundle,
}

impl<'cx> BundleCtx<'cx> {
    /// The schemas of the bundle in alphabetical order.
    pub fn sorted_schemas(&self) -> Vec<&'cx ir::Schema> {
        let mut schemas = self
            .unit
            .schemas_of(self.bundle_idx)
            .map(|(_, schema)| schema)
            .collect::<Vec<_>>();
        schemas.sort_by_key(|schema| &schema.name);
        schemas
    }

    /// Checks that the configuration has a module for every other bundle that the
    /// bundle uses.
    pub(crate) fn check_external_modules(&self) -> Result<()> {
        let mut missing = None;
        let schemas = self.unit.schemas_of(self.bundle_idx);
        let defs = schemas.flat_map(|(schema, _)| self.unit.defs_of(schema));
        for typ in defs.flat_map(|(_, def)| def.types()) {
            typ.visit_instances(&mut |instance| {
                let bundle = &self.unit[instance.def.bundle];
                let has_module = instance.def.bundle == self.bundle_idx
                    || bundle.is_internal
                    || self.cfg.external.contains_key(&bundle.metadata.name);
                if !has_module {
                    missing.get_or_insert(instance.def);
                }
            });
        }
        let Some(def) = missing else {
            return Ok(());
        };
        let path = self.unit.def_path(&self.unit[def]);
        let bundle = path.bundle;
        Err(Box::new(
            Diagnostic::error(format!(
                "No TypeScript module configured for bundle `{bundle}`, which `{path}` belongs to."
            ))
            .with_help(format!(
                "Add `{bundle}` to the `external` setting of the `ts` backend."
            )),
        ))
    }
}

/// Context of the module generated for a schema.
#[derive(Clone)]
pub struct SchemaCtx<'cx> {
    /// Context of the bundle containing the schema.
    pub bundle_ctx: BundleCtx<'cx>,
    /// Index of the schema.
    pub schema_idx: ir::SchemaIdx,
    /// The schema.
    pub schema: &'cx ir::Schema,
}

impl SchemaCtx<'_> {
    /// The name by which the module refers to the generated code of `def_ref`.
    pub fn def_name(&self, def_ref: ir::DefRef) -> String {
        let path = self
            .bundle_ctx
            .unit
            .def_path(&self.bundle_ctx.unit[def_ref]);
        let name = ts_ident(path.def);
        if def_ref.bundle != self.bundle_ctx.bundle_idx {
            format!("__bundle_{}.{}.{name}", path.bundle, path.schema)
        } else if def_ref.schema != self.schema_idx {
            format!("__schema_{}.{name}", path.schema)
        } else {
            name
        }
    }

    /// The TypeScript type for `typ`, which occurs in the definition `def`.
    pub fn resolve_type(&self, def: &ir::Def, typ: &ir::Type) -> TypeExpr {
        let instance = match &typ.kind {
            ir::TypeKind::TypeVar(var) => {
                return TypeExpr::name(&ts_ident(def[var.idx].name.as_str()));
            }
            ir::TypeKind::Instance(instance) => instance,
        };
        let args = instance
            .subst
            .iter()
            .map(|arg| self.resolve_type(def, arg))
            .collect::<Vec<_>>();
        let unit = self.bundle_ctx.unit;
        let path = unit.def_path(&unit[instance.def]).to_string();
        let mapped = self.bundle_ctx.cfg.types.table.get(&path);
        match (mapped.map(String::as_str), args.as_slice()) {
            (Some(config::SEQUENCE), [element]) => element.array(),
            // TypeScript rejects recursive type aliases through `ObjectMap`.
            (Some(config::MAP), [key, value]) if key.is_name(config::STRING) => {
                TypeExpr(quote!("{ [key: string]: @value }"))
            }
            (Some(config::MAP), [key, value]) => {
                TypeExpr(quote!(
                    "{ [key in __sidex_types.builtins.MapKey<@key>]?: @value }"
                ))
            }
            (mapped, _) => {
                let name = match mapped {
                    Some(name) => name.to_owned(),
                    None => self.def_name(instance.def),
                };
                if args.is_empty() {
                    TypeExpr::name(&name)
                } else {
                    TypeExpr(quote!("@name<@(@args), +>"))
                }
            }
        }
    }
}

/// Generates the type parameter list of `def`, which is empty if `def` is not
/// generic.
pub fn type_params(def: &ir::Def) -> Code {
    let vars = def
        .vars
        .iter()
        .map(|var| Code::from(ts_ident(var.name.as_str())))
        .collect::<Vec<_>>();
    if vars.is_empty() {
        Code::new()
    } else {
        quote!("<@(@vars), +>")
    }
}
