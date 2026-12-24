//! Queries on types and the definitions using them.

use std::collections::HashSet;
use std::collections::VecDeque;

use crate::Def;
use crate::DefIdx;
use crate::DefKind;
use crate::DefRef;
use crate::InstanceType;
use crate::Ir;
use crate::RecordTypeDef;
use crate::Type;
use crate::TypeKind;
use crate::TypeVarIdx;

impl Ir {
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

    /// All instances that occur in the types of definitions.
    ///
    /// Generic definitions count with their own type variables and with all arguments
    /// that they receive. Aliases are resolved. Each instance occurs once.
    ///
    /// The definitions must have finitely many instances, which the compiler checks.
    pub fn instances(&self) -> Vec<InstanceType> {
        let mut instances = Vec::new();
        let mut seen = HashSet::new();
        let types = self.defs.iter().flat_map(Def::types);
        let mut pending = types.cloned().collect::<VecDeque<_>>();
        while let Some(typ) = pending.pop_front() {
            self.resolve_aliases(&typ).visit_instances(&mut |instance| {
                if seen.insert(instance.key()) {
                    let types = self[instance.def].types().into_iter();
                    pending.extend(types.map(|typ| typ.substitute(&instance.subst)));
                    instances.push(instance.clone());
                }
            });
        }
        instances
    }
}

/// The definitions and type variables that a type mentions from left to right, which
/// identify the type.
type InstanceKey = Vec<Result<DefIdx, TypeVarIdx>>;

impl InstanceType {
    fn key(&self) -> InstanceKey {
        let mut key = InstanceKey::new();
        self.push_key(&mut key);
        key
    }

    fn push_key(&self, key: &mut InstanceKey) {
        key.push(Ok(self.def.def));
        for arg in &self.subst {
            match &arg.kind {
                TypeKind::TypeVar(var) => key.push(Err(var.idx)),
                TypeKind::Instance(instance) => instance.push_key(key),
            }
        }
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

    /// Whether the type mentions a type variable.
    pub fn has_type_vars(&self) -> bool {
        match &self.kind {
            TypeKind::TypeVar(_) => true,
            TypeKind::Instance(instance) => instance.subst.iter().any(Self::has_type_vars),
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
