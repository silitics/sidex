//! Context of the module generated for a schema.
//!
//! [`SchemaCtx::resolve_type`] turns types of the IR into Python type
//! expressions. [`SchemaCtx::instances`] enumerates the definitions that the
//! module refers to, from which the imports follow.

use sidex_gen::ir;

use crate::config::Config;
use crate::syntax::AttrNames;
use crate::syntax::def_name;
use crate::syntax::py_ident;
use crate::syntax::subscript;

/// Context of the module generated for a schema.
pub(crate) struct SchemaCtx<'cx> {
    /// Configuration of the generator.
    pub(crate) cfg: &'cx Config,
    /// Unit containing the schema.
    pub(crate) unit: &'cx ir::Ir,
    /// Index of the bundle containing the schema.
    pub(crate) bundle_idx: ir::BundleIdx,
    /// Index of the schema.
    pub(crate) schema_idx: ir::SchemaIdx,
}

impl<'cx> SchemaCtx<'cx> {
    /// The context of the module generated for the schema of `def`.
    pub(crate) fn for_def(&self, def: &ir::Def) -> Self {
        Self {
            bundle_idx: self.unit[def.schema].bundle,
            schema_idx: def.schema,
            ..*self
        }
    }

    /// The definitions of the schema.
    pub(crate) fn defs(&self) -> impl Iterator<Item = &'cx ir::Def> + use<'cx> {
        self.unit.defs_of(self.schema_idx).map(|(_, def)| def)
    }

    /// The instances of definitions that occur in the schema.
    pub(crate) fn instances(&self) -> Vec<&'cx ir::InstanceType> {
        let mut instances = Vec::new();
        for typ in self.defs().flat_map(ir::Def::types) {
            typ.visit_instances(&mut |instance| instances.push(instance));
        }
        instances
    }

    /// The Python type expression for `typ`, which occurs in the definition
    /// `def`.
    pub(crate) fn resolve_type(&self, def: &ir::Def, typ: &ir::Type) -> String {
        match &typ.kind {
            ir::TypeKind::TypeVar(var) => def[var.idx].name.as_str().to_owned(),
            ir::TypeKind::Instance(instance) => {
                let args = instance.subst.iter();
                let mut args = args
                    .map(|arg| self.resolve_type_arg(def, arg))
                    .collect::<Vec<_>>();
                let builtin = self.unit.builtin(&self.unit[instance.def]);
                if builtin == Some(ir::Builtin::Map) && self.may_be_integer(&instance.subst[0]) {
                    let key = &args[0];
                    args[0] = format!("_typing.Annotated[{key}, _sidex.IntegerKey]");
                }
                self.def_expr(instance.def) + &subscript(&args)
            }
        }
    }

    /// The Python type expression for the type argument `arg`.
    ///
    /// Aliases of records are resolved, because the classes of cases merge payloads if
    /// the type argument is a record. Aliases and wrappers are the same in Python.
    fn resolve_type_arg(&self, def: &ir::Def, arg: &ir::Type) -> String {
        if self.unit.record_type(arg).is_some() {
            self.resolve_type(def, &self.unit.resolve_aliases(arg))
        } else {
            self.resolve_type(def, arg)
        }
    }

    /// Whether the type `key` of keys is an integer type or depends on a type variable.
    fn may_be_integer(&self, key: &ir::Type) -> bool {
        let ir::TypeKind::Instance(instance) = &key.kind else {
            return true;
        };
        let def = &self.unit[instance.def];
        let inner = match &def.kind {
            ir::DefKind::TypeAlias(alias) => &alias.aliased,
            ir::DefKind::WrapperType(wrapper) => &wrapper.wrapped,
            _ => return self.unit.builtin(def).is_some_and(ir::Builtin::is_number),
        };
        self.may_be_integer(&inner.substitute(&instance.subst))
    }

    /// Creates an allocator for the attributes of a class with the given other
    /// members.
    ///
    /// An attribute hides names in the annotations of its class, so the allocator
    /// avoids the names that the annotations in the module start with.
    pub(crate) fn attr_names(&self, members: &[&str]) -> AttrNames {
        let exprs = self
            .instances()
            .into_iter()
            .map(|instance| self.def_expr(instance.def));
        let used = exprs.map(|expr| {
            let end = expr.find(|c: char| !c.is_alphanumeric() && c != '_');
            expr[..end.unwrap_or(expr.len())].to_owned()
        });
        AttrNames::new(used.chain(members.iter().copied().map(str::to_owned)))
    }

    /// The Python type that the configuration maps a definition to.
    pub(crate) fn mapped_type(&self, def_ref: ir::DefRef) -> Option<&'cx str> {
        let path = self.unit.def_path(&self.unit[def_ref]).to_string();
        self.cfg.types.table.get(&path).map(String::as_str)
    }

    /// The Python module containing the generated code of another bundle.
    pub(crate) fn external_module(&self, bundle: ir::BundleIdx) -> &'cx str {
        let name = &self.unit[bundle].metadata.name;
        self.cfg.external.get(name).unwrap_or(name)
    }

    /// The expression by which the module refers to a definition.
    fn def_expr(&self, def_ref: ir::DefRef) -> String {
        if let Some(mapped) = self.mapped_type(def_ref) {
            return mapped.to_owned();
        }
        let def = def_name(&self.unit[def_ref]);
        let schema = &self.unit[def_ref.schema].name;
        if def_ref.schema == self.schema_idx {
            def
        } else if def_ref.bundle == self.bundle_idx {
            format!("{}.{def}", schema_alias(schema))
        } else {
            let module = self.external_module(def_ref.bundle);
            format!("{module}.{}.{def}", py_ident(schema))
        }
    }
}

/// The name under which modules import the module of another schema.
pub(crate) fn schema_alias(schema: &str) -> String {
    format!("_schema_{schema}")
}
