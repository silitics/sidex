//! Group membership of definitions.
//!
//! A bundle declares groups in its manifest, and `#[group(name = "...")]`
//! assigns a definition to one of them. A group's promise covers every type
//! its definitions use, so membership extends to all definitions of the same
//! bundle that a member uses: field types, variant payloads, wrapped and
//! aliased types, type arguments, and the response of a `#[request(...)]`.
//! The response is the only type reference in a typed attribute that membership
//! follows because it is the only one describing data a member's consumers
//! exchange. Membership stops at bundle boundaries because group declarations
//! belong to a bundle.

use std::collections::BTreeSet;

use sidex::formats::json;
use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;

use crate::raw;

/// Set [`ir::Def::groups`] for every definition in `ir`.
///
/// Reports an error for each `#[group(...)]` naming a group that the
/// definition's bundle does not declare.
pub fn assign_groups(ir: &mut ir::Ir) {
    let mut groups = vec![BTreeSet::new(); ir.defs.len()];
    for (idx, def) in ir.defs.iter().enumerate() {
        if let Err(error) = extend_groups(ir, ir::DefIdx::from(idx), def, &mut groups) {
            error.with_span(def.span.clone()).emit();
        }
    }
    for (def, groups) in ir.defs.iter_mut().zip(groups) {
        def.groups = groups.into_iter().collect();
    }
}

/// Render a Markdown paragraph for each group of `def`, in name order,
/// suitable for prepending to the rendered doc comment. Returns `""` when
/// `def` belongs to no group.
pub fn render_group_prelude(ir: &ir::Ir, def: &ir::Def) -> String {
    let declared = &ir.bundle_of(def).groups;
    def.groups
        .iter()
        .map(|name| {
            let group = declared
                .get(name)
                .expect("`assign_groups` only assigns groups declared by the definition's bundle");
            format!("**Group `{name}`:** {}\n\n", group.description.trim())
        })
        .collect()
}

/// Add the definitions that `def` uses to the groups that it is assigned to.
fn extend_groups(
    ir: &ir::Ir,
    idx: ir::DefIdx,
    def: &ir::Def,
    groups: &mut [BTreeSet<String>],
) -> Result<()> {
    let bundle = ir.bundle_of(def);
    let assigned = ir::decode_typed_attrs::<Vec<raw::DefGroup>>(&def.typed_attrs, "group")?;
    for raw::DefGroup { name, .. } in assigned.unwrap_or_default() {
        if bundle.groups.contains_key(&name) {
            extend_membership(ir, idx, &name, groups)?;
        } else {
            report_undeclared_group(bundle, def, &name);
        }
    }
    Ok(())
}

/// Report that `def` names the group `name`, which `bundle` does not declare.
fn report_undeclared_group(bundle: &ir::Bundle, def: &ir::Def, name: &str) {
    Diagnostic::error(format!(
        "Group `{name}` is not declared in the manifest of bundle `{}`.",
        bundle.metadata.name
    ))
    .with_help(format!(
        "Declare the group with a `[groups.{name}]` table in `sidex.toml`."
    ))
    .with_labeled_span(def.span.clone(), "assigned to an undeclared group")
    .emit();
}

/// Add `name` to `root` and every definition of its bundle reachable from it.
fn extend_membership(
    ir: &ir::Ir,
    root: ir::DefIdx,
    name: &str,
    groups: &mut [BTreeSet<String>],
) -> Result<()> {
    let bundle = ir[ir[root].schema].bundle;
    let mut pending = vec![root];
    while let Some(idx) = pending.pop() {
        if !groups[idx.idx()].insert(name.to_owned()) {
            continue;
        }
        pending.extend(
            used_defs(&ir[idx])?
                .into_iter()
                .filter(|def_ref| def_ref.bundle == bundle)
                .map(|def_ref| def_ref.def),
        );
    }
    Ok(())
}

/// Collect the definitions that `def` uses directly.
fn used_defs(def: &ir::Def) -> Result<Vec<ir::DefRef>> {
    let mut used = Vec::new();
    for typ in def.types() {
        typ.visit_instances(&mut |instance| used.push(instance.def));
    }
    let response = def
        .typed_attrs
        .get("request")
        .and_then(|request| request.get("response"));
    if let Some(response) = response {
        used.push(json::from_value(response)?);
    }
    Ok(used)
}
