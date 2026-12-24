//! Detection of generic definitions with infinitely many instances.
//!
//! A record like `record Nested<T> { next?: Nested<[T]> }` mentions `Nested<[string]>`,
//! `Nested<[[string]]>`, and so on for `Nested<string>`. Generators and compilers that
//! translate instances one by one would never finish.
//!
//! The type arguments grow without bounds if a type variable flows back into itself as
//! part of a larger argument. So the check follows the flow between type variables: The
//! mention of `Def<[T]>` lets `T` flow into the variable of `Def`, and it grows on the
//! way.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;

/// Type variable of a definition.
type Var = (ir::DefIdx, usize);

/// Reports definitions that mention ever larger instances of themselves.
pub(crate) fn check_expansion(ir: &ir::Ir) {
    let mut flows = BTreeMap::<Var, BTreeSet<Var>>::new();
    let mut growing = Vec::new();
    for (idx, def) in ir.defs.iter().enumerate() {
        let source = ir::DefIdx::from(idx);
        let mut visit = |instance: &ir::InstanceType| {
            for (target, arg) in instance.subst.iter().enumerate() {
                let target = (instance.def.def, target);
                for var in vars_of(arg) {
                    let var = (source, var);
                    flows.entry(var).or_default().insert(target);
                    if matches!(arg.kind, ir::TypeKind::Instance(_)) {
                        growing.push((var, target));
                    }
                }
            }
        };
        for typ in def.types() {
            typ.visit_instances(&mut visit);
        }
    }

    let mut reported = BTreeSet::new();
    for (var, target) in growing {
        let (def, _) = var;
        if reaches(&flows, target, var) && reported.insert(def) {
            let def = &ir[def];
            Diagnostic::error(format!(
                "Generic type `{}` mentions ever larger instances of itself.",
                def.name.as_str()
            ))
            .with_labeled_span(def.span.clone(), "this type has infinitely many instances")
            .emit();
        }
    }
}

/// The type variables that occur in `typ`.
fn vars_of(typ: &ir::Type) -> BTreeSet<usize> {
    match &typ.kind {
        ir::TypeKind::TypeVar(var) => BTreeSet::from([var.idx.idx()]),
        ir::TypeKind::Instance(instance) => instance.subst.iter().flat_map(vars_of).collect(),
    }
}

/// Whether `source` flows into `target`.
fn reaches(flows: &BTreeMap<Var, BTreeSet<Var>>, source: Var, target: Var) -> bool {
    let mut reached = BTreeSet::new();
    let mut pending = vec![source];
    while let Some(var) = pending.pop() {
        if var == target {
            return true;
        }
        if reached.insert(var) {
            pending.extend(flows.get(&var).into_iter().flatten());
        }
    }
    false
}
