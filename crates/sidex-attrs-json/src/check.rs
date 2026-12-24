//! Checks that schemas have a well-defined JSON representation.
//!
//! The checks run after type references are resolved, because inline fields and
//! record payloads merge the fields of other definitions into one JSON object.

use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::hash_map::Entry;
use std::iter;

use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Label;
use sidex_diagnostics::Result;
use sidex_ir as ir;

use crate::JsonTaggedAttr;
use crate::JsonVariantTypeAttrs;
use crate::field_attrs;
use crate::record_type_attrs;
use crate::variant_attrs;
use crate::variant_type_attrs;

/// Rejects invalid inline fields, duplicate names in flattened JSON objects,
/// and invalid fallback cases.
pub fn check(unit: &ir::Ir) {
    for (idx, def) in unit.defs.iter().enumerate() {
        let result = match &def.kind {
            ir::DefKind::RecordType(record) => check_record(unit, ir::DefIdx::from(idx), record),
            ir::DefKind::VariantType(variant) => check_variant(unit, def, variant),
            _ => continue,
        };
        if let Err(error) = result {
            error.emit();
        }
    }
}

/// Checks each field locally and names across the entire flattened record.
fn check_record(unit: &ir::Ir, idx: ir::DefIdx, record: &ir::RecordTypeDef) -> Result<()> {
    let record_attrs = record_type_attrs(&unit[idx])?;
    for field in &record.fields {
        let attrs = field_attrs(field).map_err(|error| error.with_span(field.span.clone()))?;
        if attrs.inline {
            check_inline_field(unit, field, &attrs.aliases);
        } else {
            check_aliases(field, record_attrs.field_name(field, &attrs), attrs.aliases);
        }
    }

    let mut names = HashMap::<String, JsonField>::new();
    for field in FlattenedFields::collect(unit, idx, &[], unit[idx].name.as_str())? {
        match names.entry(field.name.clone()) {
            // Duplicates within one inline field are reported when checking its record.
            Entry::Occupied(other) if other.get().introducer != field.introducer => {
                report_duplicate_name(&field, other.get(), &field.introducer_span);
            }
            Entry::Occupied(_) => {}
            Entry::Vacant(entry) => {
                entry.insert(field);
            }
        }
    }
    Ok(())
}

/// Checks that a field can be inlined into the enclosing object.
fn check_inline_field(unit: &ir::Ir, field: &ir::Field, aliases: &[String]) {
    if !aliases.is_empty() {
        report(
            &field.span,
            "`#[json(alias(...))]` cannot be used on an inline field.",
            "inline field has no JSON key",
        );
    }
    if field.is_optional {
        report(
            &field.span,
            "`#[json(inline)]` requires a nonoptional field.",
            "optional inline field",
        );
    }
    if unit.wrapped_record(&field.typ).is_none() {
        report(
            &field.span,
            "`#[json(inline)]` requires a record type, or an alias or wrapper of a record.",
            "not a record",
        );
    }
}

/// Checks that the aliases of a field differ from its JSON name and each other.
fn check_aliases(field: &ir::Field, name: String, aliases: Vec<String>) {
    let mut names = HashSet::from([name]);
    for alias in aliases {
        if !names.insert(alias.clone()) {
            report(
                &field.span,
                &format!("JSON field alias `{alias}` repeats the field's name or another alias."),
                "duplicate JSON alias",
            );
        }
    }
}

fn check_variant(unit: &ir::Ir, def: &ir::Def, variant: &ir::VariantTypeDef) -> Result<()> {
    let attrs = variant_type_attrs(def).map_err(|error| error.with_span(def.span.clone()))?;
    check_fallback_cases(def, variant)?;
    if attrs.tagged == JsonTaggedAttr::Internally {
        check_tag_name(unit, def, variant, &attrs)?;
    }
    Ok(())
}

/// Checks that at most one case is a fallback and that it accepts any value.
fn check_fallback_cases(def: &ir::Def, variant: &ir::VariantTypeDef) -> Result<()> {
    let mut fallback = None;
    for case in &variant.variants {
        let attrs = variant_attrs(case).map_err(|error| error.with_span(case.span.clone()))?;
        if !attrs.fallback {
            continue;
        }
        if let Some(first) = fallback.replace(case) {
            report(
                &case.span,
                &format!(
                    "Variant `{}` has more than one `#[json(fallback)]` case: `{}` and `{}`.",
                    def.name.as_str(),
                    first.name.as_str(),
                    case.name.as_str(),
                ),
                "second fallback case",
            );
        }
        if case.typ.is_none() {
            report(
                &case.span,
                "`#[json(fallback)]` requires a case with a payload.",
                "fallback case without payload",
            );
        }
        if attrs.name.is_some() || attrs.rename.is_some() || attrs.content.is_some() {
            report(
                &case.span,
                "`#[json(fallback)]` cannot be combined with `name`, `rename`, or `content`.",
                "fallback case has no JSON name",
            );
        }
    }
    Ok(())
}

/// Checks that no record payload of an internally tagged variant has a field
/// with the name of the tag.
fn check_tag_name(
    unit: &ir::Ir,
    def: &ir::Def,
    variant: &ir::VariantTypeDef,
    attrs: &JsonVariantTypeAttrs,
) -> Result<()> {
    for case in &variant.variants {
        let case_attrs = variant_attrs(case).map_err(|error| error.with_span(case.span.clone()))?;
        if case_attrs.content.is_some() || case_attrs.fallback {
            continue;
        }
        let Some(record) = case.typ.as_ref().and_then(|typ| unit.wrapped_record(typ)) else {
            continue;
        };
        let path = format!("{}::{}", def.name.as_str(), case.name.as_str());
        let tag = JsonField {
            name: attrs.tag.clone(),
            path: format!("{path} tag"),
            span: case.span.clone(),
            introducer: 0,
            introducer_span: case.span.clone(),
        };
        for field in FlattenedFields::collect(unit, record.def.def, &record.subst, &path)? {
            if field.name == tag.name {
                report_duplicate_name(&field, &tag, &field.span);
            }
        }
    }
    Ok(())
}

/// One wire key, its path through inline fields, and the field introducing it.
struct JsonField {
    name: String,
    path: String,
    span: Option<ir::Span>,
    /// Index of the field in the outermost record.
    introducer: usize,
    introducer_span: Option<ir::Span>,
}

/// Collector for the wire keys of a record including its inline fields.
struct FlattenedFields<'ir> {
    unit: &'ir ir::Ir,
    /// The records that are being flattened, from the outermost to the
    /// innermost.
    active: Vec<ir::DefIdx>,
}

impl FlattenedFields<'_> {
    /// Collects the wire keys of the record `idx` with the type arguments
    /// `subst` in declaration order.
    fn collect(
        unit: &ir::Ir,
        idx: ir::DefIdx,
        subst: &[ir::Type],
        path: &str,
    ) -> Result<Vec<JsonField>> {
        let mut collector = FlattenedFields {
            unit,
            active: Vec::new(),
        };
        collector.record(idx, subst, path)
    }

    fn record(
        &mut self,
        idx: ir::DefIdx,
        subst: &[ir::Type],
        path: &str,
    ) -> Result<Vec<JsonField>> {
        // Repeated records still contribute their own keys, but following their
        // inline edges again would never terminate.
        let recursive = self.active.contains(&idx);
        let def = &self.unit[idx];
        let ir::DefKind::RecordType(record) = &def.kind else {
            unreachable!("callers resolve record types");
        };
        let attrs = record_type_attrs(def).map_err(|error| error.with_span(def.span.clone()))?;
        self.active.push(idx);
        let mut fields = Vec::new();
        for (introducer, field) in record.fields.iter().enumerate() {
            let field_attrs =
                field_attrs(field).map_err(|error| error.with_span(field.span.clone()))?;
            let path = format!("{path}.{}", field.name.as_str());
            if !field_attrs.inline {
                let name = attrs.field_name(field, &field_attrs);
                for name in iter::once(name).chain(field_attrs.aliases) {
                    fields.push(JsonField {
                        name,
                        path: path.clone(),
                        span: field.span.clone(),
                        introducer,
                        introducer_span: field.span.clone(),
                    });
                }
            } else if !recursive
                && let Some(inner) = self.unit.wrapped_record(&field.typ.substitute(subst))
            {
                for inner in self.record(inner.def.def, &inner.subst, &path)? {
                    fields.push(JsonField {
                        introducer,
                        introducer_span: field.span.clone(),
                        ..inner
                    });
                }
            }
        }
        self.active.pop();
        Ok(fields)
    }
}

/// Reports a restriction of a field or case at its span.
fn report(span: &Option<ir::Span>, message: &str, label: &str) {
    Diagnostic::error(message)
        .with_labeled_span(span.clone(), label)
        .emit();
}

/// Reports both sources of a wire key at the span of the duplicate.
fn report_duplicate_name(field: &JsonField, other: &JsonField, span: &Option<ir::Span>) {
    let mut diagnostic = Diagnostic::error(format!(
        "JSON field name `{}` occurs more than once: `{}` conflicts with `{}`.",
        field.name, field.path, other.path,
    ))
    .with_labeled_span(
        span.clone(),
        format!(
            "duplicate JSON field `{}` from `{}`",
            field.name, field.path
        ),
    );
    if let Some(span) = &other.introducer_span {
        diagnostic.add_label(Label::new(
            span.clone(),
            format!("first JSON field `{}` from `{}`", other.name, other.path),
        ));
    }
    diagnostic.emit();
}
