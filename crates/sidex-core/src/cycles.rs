//! Detection of aliases and wrappers that contain themselves.
//!
//! Resolving an alias replaces it with its aliased type until no aliases are left, and
//! some code looks through wrappers in the same way. Neither would terminate for
//! definitions like `alias A: [A]` or `wrapper W: W`. Recursion through records,
//! variants, and the elements of collections in wrappers is fine because it ends at these
//! types.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;

/// Reports aliases and wrappers that contain themselves, and replaces their types with
/// `placeholder`.
pub(crate) fn break_cycles(ir: &mut ir::Ir, placeholder: &ir::Type) {
    // Resolving aliases in wrappers only terminates after breaking the cycles of aliases.
    let aliases = cyclic_aliases(ir);
    replace_types(ir, &aliases, placeholder);
    let wrappers = cyclic_wrappers(ir);
    replace_types(ir, &wrappers, placeholder);
}

fn replace_types(ir: &mut ir::Ir, defs: &[ir::DefIdx], placeholder: &ir::Type) {
    for &def in defs {
        let def = &mut ir[def];
        let (kind, typ) = match &mut def.kind {
            ir::DefKind::TypeAlias(alias) => ("Alias", &mut alias.aliased),
            ir::DefKind::WrapperType(wrapper) => ("Wrapper", &mut wrapper.wrapped),
            _ => unreachable!("only aliases and wrappers should have cycles"),
        };
        *typ = placeholder.clone();
        Diagnostic::error(format!("{kind} `{}` contains itself.", def.name.as_str()))
            .with_labeled_span(def.span.clone(), "this definition never ends")
            .with_help("Use a record or a variant for recursive types.")
            .emit();
    }
}

/// Finds the aliases that reach themselves through the aliases they mention.
fn cyclic_aliases(ir: &ir::Ir) -> Vec<ir::DefIdx> {
    let mentioned = |alias: &ir::TypeAliasDef| {
        let mut aliases = Vec::new();
        alias.aliased.visit_instances(&mut |instance| {
            if let ir::DefKind::TypeAlias(_) = ir[instance.def].kind {
                aliases.push(instance.def.def);
            }
        });
        aliases
    };
    let mut cyclic = Vec::new();
    for (idx, def) in ir.defs.iter().enumerate() {
        let ir::DefKind::TypeAlias(alias) = &def.kind else {
            continue;
        };
        let mut reached = BTreeSet::new();
        let mut pending = mentioned(alias);
        while let Some(def) = pending.pop() {
            if let ir::DefKind::TypeAlias(alias) = &ir[def].kind
                && reached.insert(def)
            {
                pending.extend(mentioned(alias));
            }
        }
        let idx = ir::DefIdx::from(idx);
        if reached.contains(&idx) {
            cyclic.push(idx);
        }
    }
    cyclic
}

/// What a type can turn into by replacing wrappers with their wrapped types.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Unwrapped {
    Wrapper(ir::DefIdx),
    TypeVar(ir::TypeVarIdx),
}

/// Finds the wrappers that reach themselves by looking through wrappers.
fn cyclic_wrappers(ir: &ir::Ir) -> Vec<ir::DefIdx> {
    let mut wrappers = BTreeMap::new();
    for (idx, def) in ir.defs.iter().enumerate() {
        if let ir::DefKind::WrapperType(wrapper) = &def.kind {
            let wrapped = ir.resolve_aliases(&wrapper.wrapped);
            wrappers.insert(ir::DefIdx::from(idx), wrapped);
        }
    }

    // The sets only grow and are finite, so this reaches a fixed point.
    let mut unwrapped = BTreeMap::<ir::DefIdx, BTreeSet<Unwrapped>>::new();
    loop {
        let next = wrappers
            .iter()
            .map(|(&idx, wrapped)| (idx, unwrap(wrapped, &wrappers, &unwrapped)))
            .collect::<BTreeMap<_, _>>();
        if next == unwrapped {
            break;
        }
        unwrapped = next;
    }

    let reaches_itself =
        |&(idx, reached): &(&ir::DefIdx, &BTreeSet<_>)| reached.contains(&Unwrapped::Wrapper(*idx));
    let cyclic = unwrapped.iter().filter(reaches_itself);
    cyclic.map(|(&idx, _)| idx).collect()
}

/// Looks through the wrappers of `typ` given the `known` results for their wrapped types.
fn unwrap(
    typ: &ir::Type,
    wrappers: &BTreeMap<ir::DefIdx, ir::Type>,
    known: &BTreeMap<ir::DefIdx, BTreeSet<Unwrapped>>,
) -> BTreeSet<Unwrapped> {
    let instance = match &typ.kind {
        ir::TypeKind::TypeVar(var) => return BTreeSet::from([Unwrapped::TypeVar(var.idx)]),
        ir::TypeKind::Instance(instance) => instance,
    };
    let wrapper = instance.def.def;
    if !wrappers.contains_key(&wrapper) {
        return BTreeSet::new();
    }
    let mut unwrapped = BTreeSet::from([Unwrapped::Wrapper(wrapper)]);
    for &reached in known.get(&wrapper).into_iter().flatten() {
        match reached {
            Unwrapped::Wrapper(_) => {
                unwrapped.insert(reached);
            }
            Unwrapped::TypeVar(var) => {
                let arg = instance.subst.get(var.idx());
                unwrapped.extend(arg.into_iter().flat_map(|arg| unwrap(arg, wrappers, known)));
            }
        }
    }
    unwrapped
}
