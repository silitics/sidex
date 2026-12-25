//! Checks for inconsistent lifecycles.
//!
//! - An item whose `remove_in` version the bundle has reached is an error.
//! - An item using a deprecated type is a warning unless the item or its definition is
//!   deprecated, too, and equally for unstable types.
//! - A field that is older than its enclosing record is a warning.
//!
//! Versions that have no common scheme are not compared, because schemas often
//! outlive a versioning scheme.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;

use crate::stability::Stability;
use crate::stability::stability_of;
use crate::version;

/// Reports inconsistent lifecycles of the user's definitions.
pub fn check(ir: &ir::Ir) {
    for def in ir.user_defs() {
        if let Err(error) = check_def(ir, def) {
            error.with_span(def.span.clone()).emit();
        }
    }
}

fn check_def(ir: &ir::Ir, def: &ir::Def) -> Result<()> {
    let checker = Checker {
        ir,
        def,
        version: &ir.bundle_of(def).metadata.version,
        stability: stability_of(&def.typed_attrs)?,
    };
    let name = def.name.as_str();
    checker.check_removal(&checker.stability, name, &def.span);
    match &def.kind {
        ir::DefKind::RecordType(record) => {
            for field in &record.fields {
                let path = format!("{name}::{}", field.name.as_str());
                let stability = stability_of(&field.typed_attrs)?;
                checker.check_removal(&stability, &path, &field.span);
                checker.check_introduction(&stability, &path, &field.span);
                let user = format!("field `{path}`");
                checker.check_use(&stability, &field.typ, &user, &field.span)?;
            }
        }
        ir::DefKind::VariantType(variant) => {
            for case in &variant.variants {
                let path = format!("{name}::{}", case.name.as_str());
                let stability = stability_of(&case.typed_attrs)?;
                checker.check_removal(&stability, &path, &case.span);
                if let Some(typ) = &case.typ {
                    let user = format!("variant `{path}`");
                    checker.check_use(&stability, typ, &user, &case.span)?;
                }
            }
        }
        ir::DefKind::WrapperType(wrapper) => {
            let user = format!("wrapper `{name}`");
            checker.check_use(&checker.stability, &wrapper.wrapped, &user, &def.span)?;
        }
        ir::DefKind::TypeAlias(alias) => {
            let user = format!("alias `{name}`");
            checker.check_use(&checker.stability, &alias.aliased, &user, &def.span)?;
        }
        ir::DefKind::OpaqueType(_) => {}
    }
    Ok(())
}

/// Checks the items of one definition.
struct Checker<'ir> {
    ir: &'ir ir::Ir,
    def: &'ir ir::Def,
    /// Version of the bundle containing the definition.
    version: &'ir str,
    /// Lifecycle of the definition.
    stability: Stability,
}

impl Checker<'_> {
    /// Rejects an item whose removal is due.
    fn check_removal(&self, stability: &Stability, item: &str, span: &Option<ir::Span>) {
        let Some(remove_in) = stability
            .deprecated
            .as_ref()
            .and_then(|deprecated| deprecated.remove_in.as_deref())
        else {
            return;
        };
        if version::compare(self.version, remove_in).is_some_and(Ordering::is_ge) {
            Diagnostic::error(format!(
                "Deprecated item `{item}` was scheduled to be removed in {remove_in} \
                 (bundle version is now {}), but is still present in the schema. \
                 Remove the item or push back `remove_in`.",
                self.version
            ))
            .with_span(span.clone())
            .emit();
        }
    }

    /// Warns about a field that is older than the definition.
    fn check_introduction(&self, stability: &Stability, field: &str, span: &Option<ir::Span>) {
        let (Some(record_since), Some(field_since)) = (&self.stability.since, &stability.since)
        else {
            return;
        };
        if version::compare(&field_since.version, &record_since.version)
            .is_some_and(Ordering::is_lt)
        {
            Diagnostic::warning(format!(
                "Field `{field}` is marked `#[since(version = \"{}\")]` but its \
                 enclosing record `{}` is `#[since(version = \"{}\")]`. The \
                 field appears to predate the record, which is likely a typo.",
                field_since.version,
                self.def.name.as_str(),
                record_since.version
            ))
            .with_span(span.clone())
            .emit();
        }
    }

    /// Warns about using a type whose lifecycle neither the `user`, which has the given
    /// `stability`, nor its definition share.
    fn check_use(
        &self,
        stability: &Stability,
        typ: &ir::Type,
        user: &str,
        span: &Option<ir::Span>,
    ) -> Result<()> {
        let mut used = BTreeSet::new();
        typ.visit_instances(&mut |instance| {
            used.insert(instance.def.def);
        });
        for def in used {
            self.check_used_def(stability, &self.ir[def], user, span)?;
        }
        Ok(())
    }

    fn check_used_def(
        &self,
        stability: &Stability,
        used: &ir::Def,
        user: &str,
        span: &Option<ir::Span>,
    ) -> Result<()> {
        if self.ir.bundle_of(used).is_internal {
            return Ok(());
        }
        let is_deprecated = stability.deprecated.is_some() || self.stability.deprecated.is_some();
        let is_unstable = stability.unstable.is_some() || self.stability.unstable.is_some();
        let used_stability = stability_of(&used.typed_attrs)?;
        let name = used.name.as_str();
        if used_stability.deprecated.is_some() && !is_deprecated {
            Diagnostic::warning(format!(
                "{user} uses deprecated type `{name}`. Consider deprecating the \
                 referrer too, or migrating to the recommended replacement."
            ))
            .with_span(span.clone())
            .emit();
        }
        if used_stability.unstable.is_some() && !is_unstable {
            Diagnostic::warning(format!(
                "{user} uses unstable type `{name}` from a stable item. Either mark \
                 the referrer `#[unstable]` too, or wait until `{name}` stabilizes."
            ))
            .with_span(span.clone())
            .emit();
        }
        Ok(())
    }
}
