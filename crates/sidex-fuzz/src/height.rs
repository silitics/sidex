//! Minimal nesting of the values of recursive types.

use std::collections::HashMap;

use sidex_attrs_json::field_attrs;
use sidex_diagnostics::Result;
use sidex_ir as ir;

/// Largest height that the generator considers.
///
/// Types without values of this height usually have no finite values at all, for
/// example a record with a required field of its own type.
const MAX_HEIGHT: usize = 64;

/// Computes how deeply the smallest value of a type is nested.
///
/// Following the case with the least height always ends, while other cases may
/// lead back to the same type.
pub struct Heights<'ir> {
    ir: &'ir ir::Ir,
    /// Whether a type has values of at most the given height.
    known: HashMap<(TypeKey, usize), bool>,
}

impl<'ir> Heights<'ir> {
    pub fn new(ir: &'ir ir::Ir) -> Self {
        Self {
            ir,
            known: HashMap::new(),
        }
    }

    /// The least height of the values of `typ`, or `None` if there are no values.
    pub fn of(&mut self, typ: &ir::Type) -> Result<Option<usize>> {
        for height in 0..=MAX_HEIGHT {
            if self.has_value(typ, height)? {
                return Ok(Some(height));
            }
        }
        Ok(None)
    }

    /// Whether `typ` has a value of at most the given height.
    fn has_value(&mut self, typ: &ir::Type, height: usize) -> Result<bool> {
        let ir::TypeKind::Instance(instance) = &typ.kind else {
            return Ok(true);
        };
        let key = (type_key(typ), height);
        if let Some(&has_value) = self.known.get(&key) {
            return Ok(has_value);
        }
        let has_value = self.instance_has_value(instance, height)?;
        self.known.insert(key, has_value);
        Ok(has_value)
    }

    fn instance_has_value(&mut self, instance: &ir::InstanceType, height: usize) -> Result<bool> {
        let ir = self.ir;
        let args = &instance.subst;
        let mut has_nested = |typ: &ir::Type| {
            match height.checked_sub(1) {
                Some(height) => self.has_value(&typ.substitute(args), height),
                None => Ok(false),
            }
        };
        match &ir[instance.def].kind {
            // Sequences and maps can be empty.
            ir::DefKind::OpaqueType(_) => Ok(true),
            ir::DefKind::TypeAlias(alias) => has_nested(&alias.aliased),
            ir::DefKind::WrapperType(wrapper) => has_nested(&wrapper.wrapped),
            ir::DefKind::RecordType(record) => {
                for field in &record.fields {
                    // The fields of an inline record are always present.
                    let is_required = !field.is_optional || field_attrs(field)?.inline;
                    if is_required && !has_nested(&field.typ)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            ir::DefKind::VariantType(variant) => {
                for case in &variant.variants {
                    let has_value = match &case.typ {
                        Some(typ) => has_nested(typ)?,
                        None => true,
                    };
                    if has_value {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
}

/// The definitions in a type and its type arguments, in the order of the source.
///
/// The key is unambiguous because definitions have a fixed number of arguments.
type TypeKey = Vec<Option<ir::DefIdx>>;

fn type_key(typ: &ir::Type) -> TypeKey {
    match &typ.kind {
        ir::TypeKind::TypeVar(_) => vec![None],
        ir::TypeKind::Instance(instance) => {
            let args = instance.subst.iter().flat_map(type_key);
            [Some(instance.def.def)].into_iter().chain(args).collect()
        }
    }
}
