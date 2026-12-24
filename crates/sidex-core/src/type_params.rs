//! Checks of the type parameters of generic definitions.
//!
//! Both checks follow the flow between type variables. The mention of `Def<T>` lets `T`
//! flow into the variable of `Def`.
//!
//! # Unused Parameters
//!
//! Rust rejects parameters without effect. A parameter has an effect if it is the type of
//! a field, case, wrapper, or alias, or if it flows into the parameter of an opaque type,
//! such as a sequence, or into another parameter with an effect.
//!
//! # Infinitely Many Instances
//!
//! A record like `record Nested<T> { next?: Nested<[T]> }` mentions `Nested<[string]>`,
//! `Nested<[[string]]>`, and so on for `Nested<string>`. Generators and compilers that
//! translate instances one by one would never finish.
//!
//! The type arguments grow without bounds if a type variable flows back into itself as
//! part of a larger argument. With the mention of `Def<[T]>`, `T` grows on its way into
//! the variable of `Def`.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;

/// Type variable of a definition.
type Var = (ir::DefIdx, usize);

/// The variables that each variable flows into directly.
type Flows = BTreeMap<Var, BTreeSet<Var>>;

/// Reports unused parameters and definitions that mention ever larger instances of
/// themselves.
///
/// Returns whether all definitions have finitely many instances.
pub(crate) fn check(ir: &ir::Ir) -> bool {
    let mut var_uses = VarUses {
        ir,
        aliases: BTreeMap::new(),
    };
    let mut flows = Flows::new();
    let mut growing = Vec::new();
    // The variables that have an effect by themselves.
    let mut effective = BTreeSet::<Var>::new();
    for (idx, def) in ir.defs.iter().enumerate() {
        let source = ir::DefIdx::from(idx);
        let mut visit = |instance: &ir::InstanceType| {
            for (target, arg) in instance.subst.iter().enumerate() {
                let target = (instance.def.def, target);
                for (var, is_nested) in var_uses.of_type(arg) {
                    let var = (source, var);
                    flows.entry(var).or_default().insert(target);
                    if is_nested {
                        growing.push((var, target));
                    }
                }
            }
        };
        for typ in def.types() {
            typ.visit_instances(&mut visit);
            if let ir::TypeKind::TypeVar(var) = &typ.kind {
                effective.insert((source, var.idx.idx()));
            }
        }
        if let ir::DefKind::OpaqueType(_) = &def.kind {
            effective.extend((0..def.vars.len()).map(|var| (source, var)));
        }
    }
    // Types with errors do not mention their arguments.
    if !sidex_diagnostics::has_error() {
        check_unused(ir, &flows, &effective);
    }

    let mut reported = BTreeSet::new();
    for (var, target) in growing {
        let (def, _) = var;
        if reachable(&flows, target).contains(&var) && reported.insert(def) {
            let def = &ir[def];
            Diagnostic::error(format!(
                "Generic type `{}` mentions ever larger instances of itself.",
                def.name.as_str()
            ))
            .with_labeled_span(def.span.clone(), "this type has infinitely many instances")
            .emit();
        }
    }
    reported.is_empty()
}

/// Reports type parameters that flow into none of the `effective` ones.
fn check_unused(ir: &ir::Ir, flows: &Flows, effective: &BTreeSet<Var>) {
    for (idx, def) in ir.defs.iter().enumerate() {
        for (var, param) in def.vars.iter().enumerate() {
            let source = (ir::DefIdx::from(idx), var);
            if reachable(flows, source).is_disjoint(effective) {
                Diagnostic::error(format!(
                    "The type parameter `{}` of `{}` is unused.",
                    param.name.as_str(),
                    def.name.as_str()
                ))
                .with_labeled_span(param.name.span.clone(), "remove or use this parameter")
                .emit();
            }
        }
    }
}

/// Finds the type variables that types use after expanding aliases.
struct VarUses<'ir> {
    ir: &'ir ir::Ir,
    /// The results for the types that aliases stand for.
    aliases: BTreeMap<ir::DefIdx, BTreeMap<usize, bool>>,
}

impl VarUses<'_> {
    /// The type variables that `typ` uses, and whether they are only a part of it.
    fn of_type(&mut self, typ: &ir::Type) -> BTreeMap<usize, bool> {
        let instance = match &typ.kind {
            ir::TypeKind::TypeVar(var) => return BTreeMap::from([(var.idx.idx(), false)]),
            ir::TypeKind::Instance(instance) => instance,
        };
        let used_args = match &self.ir[instance.def].kind {
            ir::DefKind::TypeAlias(alias) => self.of_alias(instance.def.def, alias),
            _ => (0..instance.subst.len()).map(|arg| (arg, true)).collect(),
        };
        let mut vars = BTreeMap::new();
        for (arg, is_arg_nested) in used_args {
            for (var, is_nested) in self.of_type(&instance.subst[arg]) {
                *vars.entry(var).or_default() |= is_arg_nested || is_nested;
            }
        }
        vars
    }

    /// The type variables that the alias `def` uses.
    fn of_alias(&mut self, def: ir::DefIdx, alias: &ir::TypeAliasDef) -> BTreeMap<usize, bool> {
        if let Some(vars) = self.aliases.get(&def) {
            return vars.clone();
        }
        let vars = self.of_type(&alias.aliased);
        self.aliases.insert(def, vars.clone());
        vars
    }
}

/// The variables that `source` flows into, including itself.
fn reachable(flows: &Flows, source: Var) -> BTreeSet<Var> {
    let mut reached = BTreeSet::new();
    let mut pending = vec![source];
    while let Some(var) = pending.pop() {
        if reached.insert(var) {
            pending.extend(flows.get(&var).into_iter().flatten());
        }
    }
    reached
}
