//! Queries on types and the definitions using them.

use crate::Def;
use crate::DefKind;
use crate::DefRef;
use crate::InstanceType;
use crate::Ir;
use crate::RecordTypeDef;
use crate::Type;
use crate::TypeKind;

impl Ir {
    /// Replace the type variables of `typ` with the arguments `subst`, which
    /// are ordered by type variable index.
    pub fn apply_subst(&self, typ: &Type, subst: &[Type]) -> Type {
        typ.substitute(subst)
    }

    /// Replace every alias in `typ`, including its type arguments, with the
    /// aliased type.
    pub fn resolve_aliases(&self, typ: &Type) -> Type {
        let TypeKind::Instance(instance) = &typ.kind else {
            return typ.clone();
        };
        if let DefKind::TypeAlias(alias) = &self[instance.def].kind {
            return self.resolve_aliases(&alias.aliased.substitute(&instance.subst));
        }
        typ.with_args(instance, |arg| self.resolve_aliases(arg))
    }

    /// The definition that `typ` instantiates after resolving aliases, or
    /// `None` if `typ` is a type variable.
    pub fn type_def(&self, typ: &Type) -> Option<&Def> {
        self.type_def_ref(typ).map(|def_ref| &self[def_ref])
    }

    /// Reference to the definition that `typ` instantiates after resolving
    /// aliases, or `None` if `typ` is a type variable.
    pub fn type_def_ref(&self, typ: &Type) -> Option<DefRef> {
        match self.resolve_aliases(typ).kind {
            TypeKind::TypeVar(_) => None,
            TypeKind::Instance(instance) => Some(instance.def),
        }
    }

    /// The record that `typ` instantiates after resolving aliases.
    ///
    /// Wrappers of records are not records. Use [`Ir::wrapped_record`] to look
    /// through them.
    pub fn record_type(&self, typ: &Type) -> Option<&RecordTypeDef> {
        match &self.type_def(typ)?.kind {
            DefKind::RecordType(record) => Some(record),
            _ => None,
        }
    }

    /// The instantiated record that `typ` denotes after resolving aliases and
    /// wrappers.
    pub fn wrapped_record(&self, typ: &Type) -> Option<InstanceType> {
        let TypeKind::Instance(instance) = &typ.kind else {
            return None;
        };
        let inner = match &self[instance.def].kind {
            DefKind::RecordType(_) => return Some(instance.clone()),
            DefKind::TypeAlias(alias) => &alias.aliased,
            DefKind::WrapperType(wrapper) => &wrapper.wrapped,
            _ => return None,
        };
        self.wrapped_record(&inner.substitute(&instance.subst))
    }
}

impl Def {
    /// The types that the definition's body mentions directly, in declaration
    /// order.
    pub fn types(&self) -> Vec<&Type> {
        match &self.kind {
            DefKind::TypeAlias(alias) => vec![&alias.aliased],
            DefKind::OpaqueType(_) => Vec::new(),
            DefKind::RecordType(record) => record.fields.iter().map(|field| &field.typ).collect(),
            DefKind::VariantType(variant) => {
                variant
                    .variants
                    .iter()
                    .filter_map(|case| case.typ.as_ref())
                    .collect()
            }
            DefKind::WrapperType(wrapper) => vec![&wrapper.wrapped],
        }
    }
}

impl Type {
    /// Replace the type variables with the arguments `subst`, which are ordered
    /// by type variable index. Variables without an argument remain.
    pub fn substitute(&self, subst: &[Type]) -> Type {
        match &self.kind {
            TypeKind::TypeVar(var) => subst.get(var.idx.idx()).unwrap_or(self).clone(),
            TypeKind::Instance(instance) => self.with_args(instance, |arg| arg.substitute(subst)),
        }
    }

    /// Call `visit` for the type's instance and, in order, for the instances
    /// nested in its type arguments.
    pub fn visit_instances<'ir>(&'ir self, visit: &mut impl FnMut(&'ir InstanceType)) {
        if let TypeKind::Instance(instance) = &self.kind {
            visit(instance);
            for arg in &instance.subst {
                arg.visit_instances(visit);
            }
        }
    }

    /// Copy the type, which is `instance`, with `map` applied to its arguments.
    fn with_args(&self, instance: &InstanceType, map: impl Fn(&Type) -> Type) -> Type {
        Type {
            kind: TypeKind::Instance(InstanceType {
                subst: instance.subst.iter().map(map).collect(),
                ..instance.clone()
            }),
            ..self.clone()
        }
    }
}
