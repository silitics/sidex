//! Parses raw source attributes against registered plugin attribute schemas
//! into typed JSON values that are stored on each IR node's `typed_attrs`.
//!
//! Scope of the current implementation:
//! - Records of optional / required primitive fields (bool, string, number, path).
//! - Multiple `#[plugin(...)]` instances on a single node merge into one record.
//! - Bare-path `#[plugin]` is accepted only when every field of the schema is optional,
//!   and produces an empty record.
//! - Unknown plugins are silently passed through (raw `attrs` remains the only
//!   representation). Unknown fields against a known schema emit a warning diagnostic and
//!   are dropped from the typed value.
//!
//! Out of scope (future passes):
//! - Sequence-typed fields.
//! - `#[attr(name = "...")]` / `#[attr(path)]` per-field knobs.

use std::collections::BTreeMap;

use serde_json::Value;
use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Label;
use sidex_ir as ir;

use crate::attrs_meta::AttrTarget;
use crate::attrs_meta::PluginRegistry;

/// Walk every attr-bearing node in `ir` and populate its `typed_attrs` from
/// the source attributes. Diagnostics are emitted into the active context.
pub fn populate_typed_attrs(ir: &mut ir::Ir, registry: &PluginRegistry) {
    if registry.is_empty() {
        return;
    }
    // The DefRef of `core::attrs::TypeRef` (if loaded). Used to detect
    // fields whose type is the compiler-special `TypeRef` opaque so the
    // parser can resolve their source path into a typed reference.
    let type_ref_def = find_type_ref_def(ir);
    // The DefRef of `core::attrs::Tokens` (if loaded). Used to detect fields
    // whose type is the compiler-special `Tokens` opaque so the parser can
    // capture their `{ ... }`-form source verbatim.
    let tokens_def = find_tokens_def(ir);
    let markers = SchemaMarkers {
        type_ref: type_ref_def,
        tokens: tokens_def,
    };

    // Schema-level attrs.
    for schema_idx in 0..ir.schemas.len() {
        let attrs = ir.schemas[schema_idx].attrs.clone();
        let enclosing = ir::SchemaIdx::from(schema_idx);
        let typed = parse_node_attrs(&attrs, AttrTarget::Schema, registry, ir, enclosing, markers);
        ir.schemas[schema_idx].typed_attrs = typed;
    }
    // Def / Field / Variant attrs.
    for def_idx in 0..ir.defs.len() {
        let def_attrs = ir.defs[def_idx].attrs.clone();
        let enclosing = ir.defs[def_idx].schema;
        let def_target = match &ir.defs[def_idx].kind {
            ir::DefKind::TypeAlias(_) => AttrTarget::Alias,
            ir::DefKind::OpaqueType(_) => AttrTarget::Opaque,
            ir::DefKind::RecordType(_) => AttrTarget::Record,
            ir::DefKind::VariantType(_) => AttrTarget::Variant,
            ir::DefKind::WrapperType(_) => AttrTarget::Wrapper,
        };
        // Both the kind-specific target and the generic Def target apply.
        let mut def_typed =
            parse_node_attrs(&def_attrs, def_target, registry, ir, enclosing, markers);
        let generic = parse_node_attrs(
            &def_attrs,
            AttrTarget::Def,
            registry,
            ir,
            enclosing,
            markers,
        );
        for (plugin, value) in generic {
            def_typed.entry(plugin).or_insert(value);
        }
        ir.defs[def_idx].typed_attrs = def_typed;

        // Field / variant-case attrs.
        if let ir::DefKind::RecordType(record) = ir.defs[def_idx].kind.clone() {
            let mut new_fields = record.fields.clone();
            for (field_idx, field) in record.fields.iter().enumerate() {
                let typed = parse_node_attrs(
                    &field.attrs,
                    AttrTarget::Field,
                    registry,
                    ir,
                    enclosing,
                    markers,
                );
                new_fields[field_idx].typed_attrs = typed;
            }
            ir.defs[def_idx].kind =
                ir::DefKind::RecordType(ir::RecordTypeDef::new().with_fields(new_fields));
        }
        if let ir::DefKind::VariantType(variant) = ir.defs[def_idx].kind.clone() {
            let mut new_variants = variant.variants.clone();
            for (var_idx, var) in variant.variants.iter().enumerate() {
                let typed = parse_node_attrs(
                    &var.attrs,
                    AttrTarget::VariantCase,
                    registry,
                    ir,
                    enclosing,
                    markers,
                );
                new_variants[var_idx].typed_attrs = typed;
            }
            ir.defs[def_idx].kind =
                ir::DefKind::VariantType(ir::VariantTypeDef::new().with_variants(new_variants));
        }
    }
}

/// Cached references to compiler-special opaque defs that the typed-attrs
/// parser handles in a non-generic way (`core::attrs::TypeRef`,
/// `core::attrs::Tokens`).
#[derive(Clone, Copy)]
pub(crate) struct SchemaMarkers {
    pub(crate) type_ref: Option<ir::DefRef>,
    pub(crate) tokens: Option<ir::DefRef>,
}

/// Locate the `core::attrs::TypeRef` def in the loaded bundles, or return
/// `None` if the attrs schema is not loaded (which we treat as "no TypeRef
/// resolution available").
fn find_type_ref_def(ir: &ir::Ir) -> Option<ir::DefRef> {
    find_core_attrs_def(ir, "TypeRef")
}

/// Locate the `core::attrs::Tokens` def in the loaded bundles, or return
/// `None` if the attrs schema is not loaded.
fn find_tokens_def(ir: &ir::Ir) -> Option<ir::DefRef> {
    find_core_attrs_def(ir, "Tokens")
}

fn find_core_attrs_def(ir: &ir::Ir, name: &str) -> Option<ir::DefRef> {
    for (bundle_idx, bundle) in ir.bundles.iter().enumerate() {
        if bundle.metadata.name != "core" {
            continue;
        }
        let bundle_idx = ir::BundleIdx::from(bundle_idx);
        for (schema_idx, schema) in ir.schemas_of(bundle_idx) {
            if schema.name != "attrs" {
                continue;
            }
            for (def_idx, def) in ir.defs_of(schema_idx) {
                if def.name.as_str() == name {
                    return Some(ir::DefRef::new(bundle_idx, schema_idx, def_idx));
                }
            }
        }
    }
    None
}

/// Resolve a `::`-separated `TypeRef` path against the enclosing schema's
/// import table — the same table the resolver consults during type
/// checking. Resolution walks the path one segment at a time:
///
/// 1. The first segment looks up an entry in the enclosing schema's
///    [`imports`](ir::Schema::imports) (which already includes same-schema defs, explicit
///    imports, wildcard expansions, and the implicit `core::builtins`). Absolute paths
///    (`::bundle::…`) start at the bundle table instead.
/// 2. Subsequent segments traverse a [`Bundle`](ir::ImportTarget::Bundle) by schema name
///    or a [`Schema`](ir::ImportTarget::Schema) by def name; the chain must terminate on
///    a [`Def`](ir::ImportTarget::Def).
///
/// Returns `None` if any segment fails to resolve or the chain doesn't
/// end on a definition.
fn resolve_type_ref_path(
    path: &str,
    enclosing_schema: ir::SchemaIdx,
    ir: &ir::Ir,
) -> Option<ir::DefRef> {
    let (absolute, body) = match path.strip_prefix("::") {
        Some(rest) => (true, rest),
        None => (false, path),
    };
    let mut segments = body.split("::").peekable();

    let first = segments.next()?;
    let mut current = if absolute {
        let bundle_idx = ir
            .bundles
            .iter()
            .position(|b| b.metadata.name == first)
            .map(ir::BundleIdx::from)?;
        ir::ImportTarget::Bundle(bundle_idx)
    } else {
        ir.schemas[enclosing_schema.idx()]
            .imports
            .get(first)?
            .clone()
    };

    for segment in segments {
        current = step(ir, &current, segment)?;
    }

    match current {
        ir::ImportTarget::Def(def_ref) => Some(def_ref),
        _ => None,
    }
}

/// Advance one segment along a resolved path. The transition table mirrors
/// the resolver's `resolve_segments`: a bundle resolves a child schema by
/// name; a schema resolves a child def by name; a def is terminal.
fn step(ir: &ir::Ir, current: &ir::ImportTarget, segment: &str) -> Option<ir::ImportTarget> {
    match current {
        ir::ImportTarget::Bundle(bundle_idx) => {
            for (schema_idx, schema) in ir.schemas_of(*bundle_idx) {
                if schema.name == segment {
                    return Some(ir::ImportTarget::Schema(schema_idx));
                }
            }
            None
        }
        ir::ImportTarget::Schema(schema_idx) => {
            let bundle_idx = ir.schemas[schema_idx.idx()].bundle;
            for (def_idx, def) in ir.defs_of(*schema_idx) {
                if def.name.as_str() == segment {
                    return Some(ir::ImportTarget::Def(ir::DefRef::new(
                        bundle_idx,
                        *schema_idx,
                        def_idx,
                    )));
                }
            }
            None
        }
        ir::ImportTarget::Def(_) => None,
    }
}

/// Encode a `DefRef` as a JSON object with the same shape that
/// `serde_json::to_value` would produce — three integer indices.
fn def_ref_to_json(def_ref: ir::DefRef) -> Value {
    serde_json::json!({
        "bundle": def_ref.bundle.idx(),
        "schema": def_ref.schema.idx(),
        "def": def_ref.def.idx(),
    })
}

/// Returns `true` if `field`'s type resolves to `core::attrs::TypeRef`.
fn field_is_type_ref(field: &ir::Field, ir: &ir::Ir, type_ref_def: Option<ir::DefRef>) -> bool {
    let Some(type_ref) = type_ref_def else {
        return false;
    };
    matches!(
        ir.type_def_ref(&field.typ),
        Some(def) if def == type_ref
    )
}

/// Returns `true` if `field`'s type resolves to `core::attrs::Tokens`.
fn field_is_tokens(field: &ir::Field, ir: &ir::Ir, tokens_def: Option<ir::DefRef>) -> bool {
    let Some(tokens) = tokens_def else {
        return false;
    };
    matches!(
        ir.type_def_ref(&field.typ),
        Some(def) if def == tokens
    )
}

/// Returns `true` if `field`'s type is `[core::attrs::Tokens]` (a sequence
/// of `Tokens`-typed values).
fn field_is_tokens_sequence(
    field: &ir::Field,
    ir: &ir::Ir,
    tokens_def: Option<ir::DefRef>,
) -> bool {
    let Some(tokens) = tokens_def else {
        return false;
    };
    let resolved = ir.resolve_aliases(&field.typ);
    let ir::TypeKind::Instance(instance) = &resolved.kind else {
        return false;
    };
    if !is_sequence_def(ir, instance.def) {
        return false;
    }
    let Some(inner) = instance.subst.first() else {
        return false;
    };
    matches!(
        ir.type_def_ref(inner),
        Some(def) if def == tokens
    )
}

fn is_sequence_def(ir: &ir::Ir, def_ref: ir::DefRef) -> bool {
    let bundle = &ir[def_ref.bundle];
    let schema = &ir[def_ref.schema];
    let def = &ir[def_ref];
    bundle.metadata.name == "core" && schema.name == "builtins" && def.name.as_str() == "Sequence"
}

/// Parse the typed attributes for one node (a slice of source attrs at a
/// given target position) into a per-plugin map.
fn parse_node_attrs(
    attrs: &[ir::Attr],
    target: AttrTarget,
    registry: &PluginRegistry,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
    markers: SchemaMarkers,
) -> BTreeMap<String, sidex::types::JsonValue> {
    if attrs.is_empty() {
        return BTreeMap::new();
    }
    // Group source attrs by their outer plugin id (the path of the outermost
    // List or Path attribute).
    let mut by_plugin: BTreeMap<&str, Vec<&ir::Attr>> = BTreeMap::new();
    for attr in attrs {
        let Some(plugin) = outer_plugin(attr) else {
            continue;
        };
        // The `attrs` and `attr` meta-attributes are processed by the
        // compiler itself; they don't end up in `typed_attrs`.
        if plugin == "attrs" || plugin == "attr" {
            continue;
        }
        by_plugin.entry(plugin).or_default().push(attr);
    }

    let mut typed = BTreeMap::new();
    for (plugin, plugin_attrs) in by_plugin {
        let Some(entry) = registry.get_entry(plugin, target) else {
            // Unknown plugin for this target — leave raw attrs as the only
            // representation. This is intentionally silent; tools like
            // `sidex check` could opt in to a stricter mode later.
            continue;
        };
        let schema_def = &ir[entry.def];
        let result = if entry.repeated {
            parse_against_schema_repeated(&plugin_attrs, schema_def, ir, enclosing_schema, markers)
        } else {
            parse_against_schema(&plugin_attrs, schema_def, ir, enclosing_schema, markers)
        };
        match result {
            Ok(value) => {
                typed.insert(plugin.to_owned(), sidex::types::JsonValue::from(value));
            }
            Err(diag) => {
                diag.emit();
            }
        }
    }
    typed
}

/// Parse plugin attributes in *repeated* mode: each source attribute parses
/// independently into one record, all results appended to a JSON array.
fn parse_against_schema_repeated(
    attrs: &[&ir::Attr],
    def: &ir::Def,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
    markers: SchemaMarkers,
) -> Result<Value, Box<Diagnostic>> {
    let mut items = Vec::with_capacity(attrs.len());
    for attr in attrs {
        let one = parse_against_schema(&[attr], def, ir, enclosing_schema, markers)?;
        items.push(one);
    }
    Ok(Value::Array(items))
}

/// Return the outer plugin id of an attribute, or `None` for bare assigns
/// or anonymous-value attributes (which can't be top-level plugin attrs).
fn outer_plugin(attr: &ir::Attr) -> Option<&str> {
    match &attr.kind {
        ir::AttrKind::Path(p) => Some(p.as_str()),
        ir::AttrKind::List(l) => Some(l.path.as_str()),
        ir::AttrKind::Assign(_) | ir::AttrKind::Value(_) => None,
    }
}

/// Parse the merged contents of a plugin's attributes on a node against the
/// plugin's schema def, returning a JSON value matching the schema.
fn parse_against_schema(
    attrs: &[&ir::Attr],
    def: &ir::Def,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
    markers: SchemaMarkers,
) -> Result<Value, Box<Diagnostic>> {
    match &def.kind {
        ir::DefKind::RecordType(record) => {
            parse_record(attrs, def, record, ir, enclosing_schema, markers)
        }
        // TODO(typed-attrs): variant / opaque / alias / wrapper schemas.
        _ => Err(Box::new(Diagnostic::error(format!(
            "Plugin attribute schema `{}` must be a record. Variants and other shapes are not supported yet.",
            def.name.as_str()
        )).with_span(attrs.first().and_then(|a| a.span.clone())))),
    }
}

/// Parse a list of plugin attributes against a record-shaped schema.
fn parse_record(
    plugin_attrs: &[&ir::Attr],
    def: &ir::Def,
    record: &ir::RecordTypeDef,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
    markers: SchemaMarkers,
) -> Result<Value, Box<Diagnostic>> {
    let mut object = serde_json::Map::new();
    let all_optional = record.fields.iter().all(|f| f.is_optional);

    for plugin_attr in plugin_attrs {
        let args: Vec<&ir::Attr> = match &plugin_attr.kind {
            ir::AttrKind::Path(_) => {
                if all_optional {
                    Vec::new()
                } else {
                    return Err(Box::new(
                        Diagnostic::error(format!(
                            "`{}` requires arguments — schema `{}` has required fields.",
                            outer_plugin(plugin_attr).unwrap_or("?"),
                            def.name.as_str(),
                        ))
                        .with_span(plugin_attr.span.clone())
                        .with_label(Label::new(
                            plugin_attr
                                .span
                                .clone()
                                .unwrap_or_else(|| ir::Span::new(ir::SourceIdx::from(0), 0, 0)),
                            "expected `(...)` form",
                        )),
                    ));
                }
            }
            ir::AttrKind::List(list) => list.args.iter().collect(),
            ir::AttrKind::Assign(_) => {
                return Err(Box::new(
                    Diagnostic::error(
                        "Top-level plugin attribute must be a list, not an assignment.",
                    )
                    .with_span(plugin_attr.span.clone()),
                ));
            }
            ir::AttrKind::Value(_) => {
                return Err(Box::new(
                    Diagnostic::error(
                        "Top-level plugin attribute must be a list, not an anonymous value.",
                    )
                    .with_span(plugin_attr.span.clone()),
                ));
            }
        };

        for arg in args {
            // Anonymous-value (positional) args bind to the first schema
            // field of type `core::attrs::Tokens`. This is the convention
            // for `#[validate({ ... }, message = "...")]` and similar
            // expression-body plugins; named args still take precedence.
            if let ir::AttrKind::Value(value) = &arg.kind {
                let Some(field) = record
                    .fields
                    .iter()
                    .find(|f| field_is_tokens(f, ir, markers.tokens))
                else {
                    return Err(Box::new(
                        Diagnostic::error(format!(
                            "`{}` does not accept a positional `{{ … }}` value — \
                             schema `{}` has no `Tokens`-typed field.",
                            outer_plugin(plugin_attr).unwrap_or("?"),
                            def.name.as_str(),
                        ))
                        .with_span(arg.span.clone()),
                    ));
                };
                let ir::AttrValue::Tokens(tokens) = value else {
                    return Err(Box::new(
                        Diagnostic::error(format!(
                            "Field `{}` expects a `{{ … }}`-form value, got a {}.",
                            field.name.as_str(),
                            attr_value_kind_name(value),
                        ))
                        .with_span(arg.span.clone()),
                    ));
                };
                insert_or_extend(
                    &mut object,
                    field.name.as_str(),
                    tokens_value_to_json(tokens),
                );
                continue;
            }
            let Some(name) = arg_name(arg) else {
                return Err(Box::new(
                    Diagnostic::error("Attribute argument must have a name.")
                        .with_span(arg.span.clone()),
                ));
            };
            let Some(field) = record.fields.iter().find(|f| field_source_name(f) == name) else {
                Diagnostic::warning(format!(
                    "Unknown attribute field `{}` for schema `{}`.",
                    name,
                    def.name.as_str()
                ))
                .with_span(arg.span.clone())
                .emit();
                continue;
            };
            let value = parse_field_value(arg, field, ir, enclosing_schema, markers)?;
            insert_or_extend(&mut object, field.name.as_str(), value);
        }
    }

    Ok(Value::Object(object))
}

/// Extract the name of an attribute argument, regardless of kind.
/// Anonymous-value (`AttrKind::Value`) args have no name.
fn arg_name(arg: &ir::Attr) -> Option<&str> {
    match &arg.kind {
        ir::AttrKind::Path(p) => Some(p.as_str()),
        ir::AttrKind::List(l) => Some(l.path.as_str()),
        ir::AttrKind::Assign(a) => Some(a.path.as_str()),
        ir::AttrKind::Value(_) => None,
    }
}

/// Parse a single attribute argument's value into JSON, given the schema
/// field it's targeting. Handles:
///   * Primitive AttrValue leaves (Bool / Number / String / Path).
///   * Bool fields with bare-path source args (`#[plugin(my_flag)]` → true).
///   * Nested record-typed fields: bare path → all-default record; list `name(args)` →
///     recurse into the record's fields.
///   * Variant-typed fields with tag-only cases: source `name = path` resolves to the
///     matching variant case; output is the canonical tag as a JSON string (the shape
///     serde gives `serialize_tag`).
///   * `core::attrs::TypeRef` fields: path resolves to a `DefRef`.
///   * Sequence-of-string fields: source list `name(item1, item2, ...)` produces a JSON
///     array of strings — each item must be a path or string literal. Multiple
///     occurrences of the same field accumulate.
fn parse_field_value(
    arg: &ir::Attr,
    field: &ir::Field,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
    markers: SchemaMarkers,
) -> Result<Value, Box<Diagnostic>> {
    if field_is_type_ref(field, ir, markers.type_ref) {
        return parse_type_ref_field(arg, field, ir, enclosing_schema);
    }
    if field_is_tokens(field, ir, markers.tokens) {
        return parse_tokens_field(arg, field);
    }
    if field_is_tokens_sequence(field, ir, markers.tokens) {
        return parse_tokens_sequence_field(arg, field);
    }
    if let Some((nested_def, nested_record)) = field_record_schema(field, ir) {
        return parse_nested_record_field(
            arg,
            nested_def,
            nested_record,
            ir,
            enclosing_schema,
            markers,
        );
    }
    if let Some((variant_def, variant)) = field_variant_schema(field, ir) {
        return parse_variant_field(arg, variant_def, variant);
    }
    if field_is_string_sequence(field, ir) {
        return parse_string_sequence_field(arg, field);
    }
    match &arg.kind {
        ir::AttrKind::Assign(assign) => Ok(attr_value_to_json(&assign.value)),
        ir::AttrKind::Path(_) => Ok(Value::Bool(true)),
        ir::AttrKind::List(_) => {
            Err(Box::new(
                Diagnostic::error(format!(
                    "Field `{}` is a primitive but the source attribute is a list.",
                    field.name.as_str(),
                ))
                .with_span(arg.span.clone()),
            ))
        }
        ir::AttrKind::Value(value) => Ok(attr_value_to_json(value)),
    }
}

/// Parse a variant-typed field. Currently supports tag-only cases only:
/// the source must be `name = <path>` where `<path>` matches one of the
/// variant's case names (case-insensitive); the JSON output is the
/// canonical case name as a string.
fn parse_variant_field(
    arg: &ir::Attr,
    def: &ir::Def,
    variant: &ir::VariantTypeDef,
) -> Result<Value, Box<Diagnostic>> {
    let ir::AttrKind::Assign(assign) = &arg.kind else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` expects a variant tag (e.g., `{} = SomeCase`).",
                field_name_for_diag(arg),
                field_name_for_diag(arg),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    let ir::AttrValue::Path(tag) = &assign.value else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` expects a variant tag, not a literal value.",
                field_name_for_diag(arg),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    let case = variant
        .variants
        .iter()
        .find(|c| c.name.as_str().eq_ignore_ascii_case(tag));
    let Some(case) = case else {
        let known: Vec<&str> = variant.variants.iter().map(|c| c.name.as_str()).collect();
        return Err(Box::new(
            Diagnostic::error(format!(
                "Unknown variant case `{}` for `{}`. Expected one of: {}.",
                tag,
                def.name.as_str(),
                known.join(", ")
            ))
            .with_span(arg.span.clone()),
        ));
    };
    if case.typ.is_some() {
        return Err(Box::new(Diagnostic::error(format!(
            "Variant case `{}::{}` carries a payload, which is not yet supported in attribute schemas.",
            def.name.as_str(),
            case.name.as_str()
        ))
        .with_span(arg.span.clone())));
    }
    Ok(Value::String(case.name.as_str().to_owned()))
}

/// Parse an attribute argument that targets a field of type
/// `core::attrs::Tokens`. The source must be `name = { ... }`, producing a
/// JSON object `{ "text": "...", "span": { ... } }`.
fn parse_tokens_field(arg: &ir::Attr, field: &ir::Field) -> Result<Value, Box<Diagnostic>> {
    let tokens = expect_tokens_assign(arg, field)?;
    Ok(tokens_value_to_json(tokens))
}

/// Parse an attribute argument that targets a field of type
/// `[core::attrs::Tokens]`. Each `name = { ... }` occurrence appends to the
/// resulting JSON array; multiple `#[plugin(name = { ... }, name = { ... })]`
/// instances accumulate.
fn parse_tokens_sequence_field(
    arg: &ir::Attr,
    field: &ir::Field,
) -> Result<Value, Box<Diagnostic>> {
    let tokens = expect_tokens_assign(arg, field)?;
    Ok(Value::Array(vec![tokens_value_to_json(tokens)]))
}

fn expect_tokens_assign<'a>(
    arg: &'a ir::Attr,
    field: &ir::Field,
) -> Result<&'a ir::TokensValue, Box<Diagnostic>> {
    let ir::AttrKind::Assign(assign) = &arg.kind else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` expects a `{{ ... }}`-form value (e.g., `{} = {{ ... }}`).",
                field.name.as_str(),
                field.name.as_str(),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    let ir::AttrValue::Tokens(tokens) = &assign.value else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` expects a `{{ ... }}`-form value, got a {}.",
                field.name.as_str(),
                attr_value_kind_name(&assign.value),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    Ok(tokens)
}

fn attr_value_kind_name(value: &ir::AttrValue) -> &'static str {
    match value {
        ir::AttrValue::Bool(_) => "boolean",
        ir::AttrValue::Number(_) => "number",
        ir::AttrValue::String(_) => "string",
        ir::AttrValue::Path(_) => "path",
        ir::AttrValue::Tokens(_) => "tokens",
    }
}

fn parse_type_ref_field(
    arg: &ir::Attr,
    field: &ir::Field,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
) -> Result<Value, Box<Diagnostic>> {
    let ir::AttrKind::Assign(assign) = &arg.kind else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` expects a type reference (e.g., `{} = MyType`).",
                field.name.as_str(),
                field.name.as_str(),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    let ir::AttrValue::Path(path) = &assign.value else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` expects a type reference (e.g., `{} = MyType`).",
                field.name.as_str(),
                field.name.as_str(),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    let Some(def_ref) = resolve_type_ref_path(path, enclosing_schema, ir) else {
        return Err(Box::new(
            Diagnostic::error(format!("Cannot resolve type reference `{}`.", path))
                .with_span(arg.span.clone()),
        ));
    };
    Ok(def_ref_to_json(def_ref))
}

fn parse_nested_record_field<'a>(
    arg: &ir::Attr,
    def: &'a ir::Def,
    record: &'a ir::RecordTypeDef,
    ir: &ir::Ir,
    enclosing_schema: ir::SchemaIdx,
    markers: SchemaMarkers,
) -> Result<Value, Box<Diagnostic>> {
    match &arg.kind {
        // Bare-path: parse against an empty arg list; valid only if every
        // field in the nested record is optional.
        ir::AttrKind::Path(_) => parse_record(&[arg], def, record, ir, enclosing_schema, markers),
        // List form: recurse into the record's fields.
        ir::AttrKind::List(_) => parse_record(&[arg], def, record, ir, enclosing_schema, markers),
        ir::AttrKind::Assign(_) => {
            Err(Box::new(
                Diagnostic::error(format!(
                    "Field `{}` is a record — use `{}(...)` form, not `{} = ...`.",
                    field_name_for_diag(arg),
                    field_name_for_diag(arg),
                    field_name_for_diag(arg),
                ))
                .with_span(arg.span.clone()),
            ))
        }
        ir::AttrKind::Value(_) => {
            Err(Box::new(
                Diagnostic::error(
                    "Anonymous `{ … }` values aren't valid for record-typed schema fields.",
                )
                .with_span(arg.span.clone()),
            ))
        }
    }
}

fn field_name_for_diag(arg: &ir::Attr) -> &str {
    arg_name(arg).unwrap_or("?")
}

/// Returns the resolved record def for `field`, or `None` if `field`'s type
/// is not a record (or aliases through to one).
fn field_record_schema<'a>(
    field: &ir::Field,
    ir: &'a ir::Ir,
) -> Option<(&'a ir::Def, &'a ir::RecordTypeDef)> {
    let def_ref = ir.type_def_ref(&field.typ)?;
    let def = &ir[def_ref];
    if let ir::DefKind::RecordType(record) = &def.kind {
        Some((def, record))
    } else {
        None
    }
}

/// Returns the resolved variant def for `field`, or `None` if `field`'s
/// type is not a variant.
fn field_variant_schema<'a>(
    field: &ir::Field,
    ir: &'a ir::Ir,
) -> Option<(&'a ir::Def, &'a ir::VariantTypeDef)> {
    let def_ref = ir.type_def_ref(&field.typ)?;
    let def = &ir[def_ref];
    if let ir::DefKind::VariantType(variant) = &def.kind {
        Some((def, variant))
    } else {
        None
    }
}

/// Insert `value` into `object` under `key`, accumulating arrays when both
/// the existing entry and the new value are JSON arrays. This lets repeated
/// source attribute occurrences for sequence fields (e.g. `derive(A) derive(B)`)
/// stack into a single array.
fn insert_or_extend(object: &mut serde_json::Map<String, Value>, key: &str, value: Value) {
    if let Some(existing) = object.get_mut(key)
        && let (Value::Array(existing), Value::Array(new)) = (existing, &value)
    {
        existing.extend(new.iter().cloned());
        return;
    }
    object.insert(key.to_owned(), value);
}

/// Returns true if `field`'s type is `[string]` — a `Sequence<string>` from
/// the standard library.
fn field_is_string_sequence(field: &ir::Field, ir: &ir::Ir) -> bool {
    let ir::TypeKind::Instance(instance) = &field.typ.kind else {
        return false;
    };
    let def = &ir[instance.def];
    let bundle = &ir[instance.def.bundle];
    let schema = &ir[instance.def.schema];
    if bundle.metadata.name != "core"
        || schema.name != "builtins"
        || def.name.as_str() != "Sequence"
    {
        return false;
    }
    let Some(elem) = instance.subst.first() else {
        return false;
    };
    let ir::TypeKind::Instance(elem_instance) = &elem.kind else {
        return false;
    };
    let elem_def = &ir[elem_instance.def];
    let elem_bundle = &ir[elem_instance.def.bundle];
    let elem_schema = &ir[elem_instance.def.schema];
    elem_bundle.metadata.name == "core"
        && elem_schema.name == "builtins"
        && elem_def.name.as_str() == "string"
}

/// Parse a `[string]` field. Source must be `name(item1, item2, ...)` where
/// each item is convertible to a string. Bare paths and lists are stringified
/// (so `attr(non_exhaustive)` and `attr(serde(transparent))` both work).
/// Fields marked `#[attr(string_literals)]` instead require literal string values.
fn parse_string_sequence_field(
    arg: &ir::Attr,
    field: &ir::Field,
) -> Result<Value, Box<Diagnostic>> {
    let ir::AttrKind::List(list) = &arg.kind else {
        return Err(Box::new(
            Diagnostic::error(format!(
                "Field `{}` is a sequence — use `{}(...)` form.",
                field.name.as_str(),
                field_name_for_diag(arg),
            ))
            .with_span(arg.span.clone()),
        ));
    };
    let string_literals = field.attrs.iter().any(|attr| {
        let ir::AttrKind::List(list) = &attr.kind else {
            return false;
        };
        list.path == "attr"
            && list.args.iter().any(
                |arg| matches!(&arg.kind, ir::AttrKind::Path(path) if path == "string_literals"),
            )
    });
    let mut items = Vec::with_capacity(list.args.len());
    for inner in &list.args {
        let value = if string_literals {
            match &inner.kind {
                ir::AttrKind::Value(ir::AttrValue::String(value)) => value.clone(),
                _ => {
                    return Err(Box::new(
                        Diagnostic::error("Expected a string literal.")
                            .with_span(inner.span.clone()),
                    ));
                }
            }
        } else {
            attr_to_string(inner)?
        };
        items.push(Value::String(value));
    }
    Ok(Value::Array(items))
}

/// Stringify an `ir::Attr` into a compact source-like form. Used by
/// sequence-of-string fields where each list arg may be a bare path,
/// a nested list, or an assign.
fn attr_to_string(attr: &ir::Attr) -> Result<String, Box<Diagnostic>> {
    match &attr.kind {
        ir::AttrKind::Path(p) => Ok(p.clone()),
        ir::AttrKind::List(list) => {
            let inner: Vec<String> = list
                .args
                .iter()
                .map(attr_to_string)
                .collect::<Result<_, _>>()?;
            Ok(format!("{}({})", list.path, inner.join(", ")))
        }
        ir::AttrKind::Assign(assign) => {
            Ok(format!(
                "{} = {}",
                assign.path,
                attr_value_to_compact_string(&assign.value)
            ))
        }
        ir::AttrKind::Value(value) => Ok(attr_value_to_compact_string(value)),
    }
}

fn attr_value_to_compact_string(value: &ir::AttrValue) -> String {
    match value {
        ir::AttrValue::Bool(b) => b.to_string(),
        ir::AttrValue::Number(n) => n.clone(),
        ir::AttrValue::String(s) => format!("\"{s}\""),
        ir::AttrValue::Path(p) => p.clone(),
        ir::AttrValue::Tokens(tokens) => format!("{{{}}}", tokens.text),
    }
}

/// Source-side name for a schema field. Defaults to the field's Sidex
/// identifier; a `#[attr(name = "<source>")]` annotation on the field
/// overrides it. This lets schemas use a Sidex-friendly identifier (e.g.
/// `typ`) while accepting source attributes that use a different name
/// (e.g. `#[json(type = "...")]`).
fn field_source_name(field: &ir::Field) -> &str {
    for attr in &field.attrs {
        let ir::AttrKind::List(list) = &attr.kind else {
            continue;
        };
        if list.path != "attr" {
            continue;
        }
        for arg in &list.args {
            let ir::AttrKind::Assign(assign) = &arg.kind else {
                continue;
            };
            if assign.path != "name" {
                continue;
            }
            if let ir::AttrValue::String(s) = &assign.value {
                return s;
            }
        }
    }
    field.name.as_str()
}

fn attr_value_to_json(value: &ir::AttrValue) -> Value {
    match value {
        ir::AttrValue::Bool(b) => Value::Bool(*b),
        ir::AttrValue::Number(n) => {
            n.parse::<i64>()
                .map(Value::from)
                .or_else(|_| n.parse::<f64>().map(Value::from))
                .unwrap_or_else(|_| Value::String(n.clone()))
        }
        ir::AttrValue::String(s) => Value::String(s.clone()),
        ir::AttrValue::Path(p) => Value::String(p.clone()),
        ir::AttrValue::Tokens(tokens) => tokens_value_to_json(tokens),
    }
}

/// Encode a [`TokensValue`] as the JSON shape consumed by plugin extractors:
/// `{ "text": "...", "span": { ... } }`. Used both when populating
/// `typed_attrs[plugin]` for `core::attrs::Tokens`-typed schema fields and
/// when generically lowering an `AttrValue::Tokens` into JSON.
fn tokens_value_to_json(tokens: &ir::TokensValue) -> Value {
    let mut map = ::serde_json::Map::new();
    map.insert("text".to_owned(), Value::String(tokens.text.clone()));
    if let Some(span) = &tokens.span {
        let mut span_map = ::serde_json::Map::new();
        span_map.insert("src".to_owned(), Value::Number(span.src.idx().into()));
        span_map.insert("start".to_owned(), Value::Number(span.start.into()));
        span_map.insert("end".to_owned(), Value::Number(span.end.into()));
        map.insert("span".to_owned(), Value::Object(span_map));
    }
    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use sidex_diagnostics::DiagnosticCtx;

    use super::*;
    use crate::bundle::BundleSource;
    use crate::bundle::Manifest;
    use crate::transformer::Transformer;

    fn build_ir(source: &str) -> ir::Ir {
        build_ir_multi(&[("main", source)])
    }

    /// Build an IR from one or more `(schema_name, source)` pairs in a
    /// single bundle. Used by tests that need to exercise cross-schema
    /// imports.
    fn build_ir_multi(sources: &[(&str, &str)]) -> ir::Ir {
        let mut transformer = Transformer::new();
        let mut schemas: BTreeMap<String, ir::SourceIdx> = BTreeMap::new();
        for (name, source) in sources {
            let source_id = transformer.insert_source((*source).to_owned(), None);
            schemas.insert((*name).to_owned(), source_id);
        }
        let manifest = Manifest::new(ir::Metadata::new("demo".to_owned(), "0".to_owned()));
        let bundle_idx = transformer
            .insert_bundle(BundleSource {
                manifest,
                path: None,
                schemas,
            })
            .unwrap();
        let ctx = DiagnosticCtx::new();
        ctx.exec(|| transformer.transform(bundle_idx))
    }

    #[test]
    fn registers_and_parses_typed_attrs() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "demo", target = record)]
            record DemoAttrs {
                greeting?: string,
                enabled?: bool,
            }

            #[demo(greeting = "hello", enabled = true)]
            record Target {}
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let demo = &serde_json::Value::from(
            target_def
                .typed_attrs
                .get("demo")
                .expect("typed_attrs[demo] should be populated"),
        );
        assert_eq!(demo["greeting"], serde_json::json!("hello"));
        assert_eq!(demo["enabled"], serde_json::json!(true));
    }

    #[test]
    fn unknown_plugins_are_silently_skipped() {
        let src = r#"
            #[unknown(foo = "bar")]
            record Target {}
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        assert!(
            target_def.typed_attrs.is_empty(),
            "unknown plugins must not appear in typed_attrs"
        );
        assert!(
            !target_def.attrs.is_empty(),
            "raw attrs must still be retained"
        );
    }

    /// `TypeRef` paths must resolve through explicit imports — bare names
    /// look up the schema's import table (which mirrors what the resolver
    /// builds at type-checking time), not via a same-bundle name search.
    /// Cross-schema references therefore require an `import` directive,
    /// matching how regular type expressions behave.
    #[test]
    fn type_ref_resolves_through_imports() {
        let ir = build_ir_multi(&[
            ("outputs", "record Empty {}"),
            (
                "users",
                r#"
                    import outputs::Empty

                    #[request(name = "users.Delete", response = Empty)]
                    record DeleteUserAction {}
                "#,
            ),
        ]);
        let action = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "DeleteUserAction")
            .expect("DeleteUserAction def not found");
        let request = &serde_json::Value::from(
            action
                .typed_attrs
                .get("request")
                .expect("typed_attrs[request] populated"),
        );
        let empty_def = ir
            .defs
            .iter()
            .position(|d| d.name.as_str() == "Empty")
            .expect("Empty def not found");
        assert_eq!(request["response"]["def"], serde_json::json!(empty_def));
    }

    /// Wildcard imports populate the table with every def in the target
    /// schema, so `response = Foo` works after `import other::*` even
    /// though `Foo` was never named directly.
    #[test]
    fn type_ref_resolves_through_wildcard_import() {
        let ir = build_ir_multi(&[
            ("outputs", "record Empty {}"),
            (
                "users",
                r#"
                    import outputs::*

                    #[request(name = "users.Delete", response = Empty)]
                    record DeleteUserAction {}
                "#,
            ),
        ]);
        let action = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "DeleteUserAction")
            .expect("DeleteUserAction def not found");
        assert!(action.typed_attrs.contains_key("request"));
    }

    /// Without an import the bare name doesn't resolve — the resolver no
    /// longer falls back to a sibling-schema search. Users must opt in
    /// explicitly, matching how regular type references work.
    #[test]
    fn type_ref_without_import_does_not_resolve() {
        let ir = build_ir_multi(&[
            ("outputs", "record Empty {}"),
            (
                "users",
                r#"
                    #[request(name = "users.Delete", response = Empty)]
                    record DeleteUserAction {}
                "#,
            ),
        ]);
        let action = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "DeleteUserAction")
            .expect("DeleteUserAction def not found");
        // The diagnostic is captured by the test ctx; the typed_attrs
        // simply doesn't gain a `request` entry when the path fails.
        assert!(
            !action.typed_attrs.contains_key("request"),
            "expected no request entry when the response type is not in scope"
        );
    }

    /// The auto-loaded `rpc_attrs` bundle ships a `#[request(name=…,
    /// response=…)]` plugin attribute. Users get it without an explicit
    /// import — the typed-attrs parser populates `typed_attrs["request"]`
    /// with the wire name and the resolved response `DefRef`.
    #[test]
    fn auto_loaded_request_attribute_parses() {
        let src = r#"
            record CreateUserOutput {}

            #[request(name = "users.CreateUser", response = CreateUserOutput)]
            record CreateUserAction {}
        "#;
        let ir = build_ir(src);
        let action = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "CreateUserAction")
            .expect("CreateUserAction def not found");
        let request = &serde_json::Value::from(
            action
                .typed_attrs
                .get("request")
                .expect("typed_attrs[request] populated"),
        );
        assert_eq!(request["name"], serde_json::json!("users.CreateUser"));
        let response_def = ir
            .defs
            .iter()
            .position(|d| d.name.as_str() == "CreateUserOutput")
            .expect("CreateUserOutput def not found");
        assert_eq!(request["response"]["def"], serde_json::json!(response_def));
    }

    #[test]
    fn type_ref_field_resolves_to_def_ref() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "request", target = record)]
            record RequestAttrs {
                response?: TypeRef,
            }

            record ResponseType {}

            #[request(response = ResponseType)]
            record Endpoint {}
        "#;
        let ir = build_ir(src);
        let endpoint = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Endpoint")
            .expect("Endpoint def not found");
        let request = &serde_json::Value::from(
            endpoint
                .typed_attrs
                .get("request")
                .expect("typed_attrs[request] should be populated"),
        );
        let response = &request["response"];
        // The DefRef should resolve to the ResponseType def in the same schema.
        let response_def = ir
            .defs
            .iter()
            .position(|d| d.name.as_str() == "ResponseType")
            .expect("ResponseType def not found");
        assert_eq!(response["def"], serde_json::json!(response_def));
    }

    /// End-to-end: a downstream consumer of the IR who has a typed Rust
    /// struct (here hand-coded; in practice generated from the same Sidex
    /// schema with serde derives) can deserialize a node's typed_attrs
    /// directly via serde_json::from_value. No re-parsing of raw `attrs`
    /// needed.
    #[test]
    fn round_trips_through_serde_into_typed_struct() {
        #[derive(serde::Deserialize, Debug, PartialEq, Eq, Default)]
        struct DemoAttrs {
            #[serde(default)]
            greeting: Option<String>,
            #[serde(default)]
            enabled: Option<bool>,
        }

        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "demo", target = record)]
            record DemoAttrs {
                greeting?: string,
                enabled?: bool,
            }

            #[demo(greeting = "hello", enabled = true)]
            record Target {}
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let value = &serde_json::Value::from(
            target_def
                .typed_attrs
                .get("demo")
                .expect("typed_attrs[demo] populated"),
        );
        let typed: DemoAttrs =
            serde_json::from_value(value.clone()).expect("deserializes into typed struct");
        assert_eq!(
            typed,
            DemoAttrs {
                greeting: Some("hello".to_owned()),
                enabled: Some(true),
            }
        );
    }

    /// The `pub(crate)` / `pub(super)` Rust-attribute pattern, expressed as
    /// a nested-record field. `#[rust(pub)]` populates the field with a
    /// default record; `#[rust(pub(crate))]` recursively parses `crate` as
    /// a bare-path bool flag inside the record.
    #[test]
    fn nested_record_field_models_pub_crate() {
        let src = r#"
            import ::core::attrs::*

            record PubVis {
                isCrate?: bool,
                isSuper?: bool,
            }

            #[attrs(plugin = "rust", target = field)]
            record FieldAttrs {
                pub?: PubVis,
            }

            record Target {
                #[rust(pub)]
                bare_pub: string,

                #[rust(pub(isCrate))]
                pub_crate: string,

                #[rust(pub(isSuper))]
                pub_super: string,
            }
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let ir::DefKind::RecordType(record) = &target_def.kind else {
            panic!("Target is not a record");
        };
        let pub_of = |field_name: &str| -> serde_json::Value {
            let field = record
                .fields
                .iter()
                .find(|f| f.name.as_str() == field_name)
                .expect("field not found");
            let rust = field
                .typed_attrs
                .get("rust")
                .expect("rust typed_attrs populated");
            serde_json::Value::from(rust)
                .get("pub")
                .expect("pub field present")
                .clone()
        };
        // bare `#[rust(pub)]` → empty record.
        assert_eq!(pub_of("bare_pub"), serde_json::json!({}));
        // `#[rust(pub(isCrate))]` → record with `isCrate: true`.
        assert_eq!(pub_of("pub_crate"), serde_json::json!({"isCrate": true}));
        // `#[rust(pub(isSuper))]` → record with `isSuper: true`.
        assert_eq!(pub_of("pub_super"), serde_json::json!({"isSuper": true}));
    }

    /// Variant-typed fields (with tag-only cases) accept a path as the
    /// source value and emit the canonical case name as a JSON string —
    /// the shape serde produces for unit variants without a `#[json(...)]`
    /// override.
    #[test]
    fn variant_field_accepts_tag_only_cases() {
        let src = r#"
            import ::core::attrs::*

            variant Mode {
                Internally,
                Externally,
                Adjacently,
                Implicitly,
            }

            #[attrs(plugin = "json", target = variant)]
            record VariantTypeAttrs {
                tagged?: Mode,
            }

            // Source uses lowercase tag; matching is case-insensitive,
            // canonical PascalCase comes through in the typed value.
            #[json(tagged = adjacently)]
            variant Either {
                Left,
                Right,
            }
        "#;
        let ir = build_ir(src);
        let either = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Either")
            .expect("Either def not found");
        let json_attrs = &serde_json::Value::from(
            either
                .typed_attrs
                .get("json")
                .expect("typed_attrs[json] populated"),
        );
        assert_eq!(json_attrs["tagged"], serde_json::json!("Adjacently"));
    }

    /// Sequence-of-string fields collect the bare-path/list args of each
    /// source occurrence. `derive(A, B)` populates `["A", "B"]`; nested
    /// lists like `attr(serde(transparent))` are stringified compactly.
    /// Multiple `#[demo(derive(...))]` invocations stack.
    #[test]
    fn string_sequence_fields_accumulate() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "demo", target = record)]
            record DemoAttrs {
                #[default]
                derive: [string],
                #[default]
                attr: [string],
            }

            #[demo(derive(Clone, Debug))]
            #[demo(derive(PartialEq))]
            #[demo(attr(non_exhaustive))]
            #[demo(attr(serde(transparent)))]
            record Target {}
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let demo = &serde_json::Value::from(target_def.typed_attrs.get("demo").unwrap());
        assert_eq!(
            demo["derive"],
            serde_json::json!(["Clone", "Debug", "PartialEq"])
        );
        assert_eq!(
            demo["attr"],
            serde_json::json!(["non_exhaustive", "serde(transparent)"])
        );
    }

    /// `core::attrs::Tokens`-typed fields capture the verbatim source between
    /// the `{` and `}` plus a span. Multiple occurrences of a `[Tokens]`
    /// field accumulate into a JSON array, so plugins can collect repeated
    /// expression-form attributes without a custom merge mode.
    #[test]
    fn tokens_field_captures_brace_value() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "validate", target = field)]
            record FieldRule {
                expr?: Tokens,
                message?: string,
            }

            record Target {
                #[validate(expr = { 0 <= _ <= 100 }, message = "Out of range.")]
                age: i32,
            }
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let ir::DefKind::RecordType(record) = &target_def.kind else {
            panic!("Target is not a record");
        };
        let age = record
            .fields
            .iter()
            .find(|f| f.name.as_str() == "age")
            .expect("age field not found");
        let validate = &serde_json::Value::from(
            age.typed_attrs
                .get("validate")
                .expect("typed_attrs[validate] populated"),
        );
        assert_eq!(validate["expr"]["text"], serde_json::json!("0 <= _ <= 100"));
        // The span is present and points into the originating source.
        assert!(
            validate["expr"]["span"].is_object(),
            "tokens value should carry a span"
        );
        assert_eq!(validate["message"], serde_json::json!("Out of range."));
    }

    /// Repeated `#[validate(expr = { … })]` instances accumulate into a JSON
    /// array on a `[Tokens]`-typed field. This is the shape the validate
    /// plugin's typed-attrs schema will use to collect rules.
    #[test]
    fn tokens_sequence_field_accumulates() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "validate", target = field)]
            record FieldAttrs {
                #[default]
                rules: [Tokens],
            }

            record Target {
                #[validate(rules = { 1 <= _.size })]
                #[validate(rules = { matches(_, "^[A-Z]+$") })]
                code: string,
            }
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let ir::DefKind::RecordType(record) = &target_def.kind else {
            panic!("Target is not a record");
        };
        let code = record
            .fields
            .iter()
            .find(|f| f.name.as_str() == "code")
            .expect("code field not found");
        let validate = serde_json::Value::from(
            code.typed_attrs
                .get("validate")
                .expect("rules array populated"),
        );
        let rules = validate
            .get("rules")
            .expect("rules array populated")
            .as_array()
            .expect("rules is a JSON array");
        assert_eq!(rules.len(), 2);
        // Phase 0 reconstructs body text from significant tokens via Display,
        // which is whitespace-collapsed but lex-equivalent. Plugins re-lex
        // the body either way; a future improvement is to slice the
        // originating source verbatim for nicer human-facing error messages.
        assert_eq!(rules[0]["text"], serde_json::json!("1 <= _ . size"));
        assert_eq!(
            rules[1]["text"],
            serde_json::json!("matches ( _ , \"^[A-Z]+$\" )")
        );
    }

    /// Positional `{ … }` arguments bind to the first schema field of
    /// type `core::attrs::Tokens`. Lets users write
    /// `#[validate({ 0 <= _ <= 100 })]` instead of the more verbose
    /// `#[validate(expr = { 0 <= _ <= 100 })]`.
    #[test]
    fn positional_tokens_arg_binds_to_first_tokens_field() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "validate", target = field, repeated)]
            record FieldRule {
                expr: Tokens,
                message?: string,
                code?: string,
            }

            record Target {
                #[validate({ 0 <= _ <= 100 }, message = "Out of range.")]
                #[validate({ _ != 42 }, code = "no_42")]
                age: i32,
            }
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let ir::DefKind::RecordType(record) = &target_def.kind else {
            panic!("Target is not a record");
        };
        let age = record
            .fields
            .iter()
            .find(|f| f.name.as_str() == "age")
            .expect("age field not found");
        let validate = serde_json::Value::from(
            age.typed_attrs
                .get("validate")
                .expect("typed_attrs[validate] populated"),
        );
        let rules = validate
            .as_array()
            .expect("repeated mode produces a JSON array");
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0]["expr"]["text"], serde_json::json!("0 <= _ <= 100"));
        assert_eq!(rules[0]["message"], serde_json::json!("Out of range."));
        assert_eq!(rules[1]["expr"]["text"], serde_json::json!("_ != 42"));
        assert_eq!(rules[1]["code"], serde_json::json!("no_42"));
    }

    /// `#[attrs(plugin = "...", target = "...", repeated)]`-marked schemas
    /// produce a JSON array on `typed_attrs[plugin]`, one element per source
    /// `#[plugin(...)]` instance, instead of merging fields into one record.
    /// This is the canonical shape for plugins where each attribute is a
    /// discrete unit (e.g. one validation rule per `#[validate(...)]`).
    #[test]
    fn repeated_mode_collects_one_record_per_attribute() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "validate", target = field, repeated)]
            record FieldRule {
                expr?: Tokens,
                message?: string,
                code?: string,
            }

            record Target {
                #[validate(expr = { 1 <= _.size }, message = "Required.")]
                #[validate(expr = { matches(_, "...") }, message = "Bad format.", code = "format:slug")]
                slug: string,
            }
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let ir::DefKind::RecordType(record) = &target_def.kind else {
            panic!("Target is not a record");
        };
        let slug = record
            .fields
            .iter()
            .find(|f| f.name.as_str() == "slug")
            .expect("slug field not found");
        let validate = serde_json::Value::from(
            slug.typed_attrs
                .get("validate")
                .expect("typed_attrs[validate] populated"),
        );
        let rules = validate
            .as_array()
            .expect("repeated mode produces a JSON array");
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0]["expr"]["text"], serde_json::json!("1 <= _ . size"));
        assert_eq!(rules[0]["message"], serde_json::json!("Required."));
        assert_eq!(rules[0].get("code"), None);
        assert_eq!(rules[1]["message"], serde_json::json!("Bad format."));
        assert_eq!(rules[1]["code"], serde_json::json!("format:slug"));
    }

    #[test]
    fn merges_repeated_plugin_attrs() {
        let src = r#"
            import ::core::attrs::*

            #[attrs(plugin = "demo", target = record)]
            record DemoAttrs {
                greeting?: string,
                enabled?: bool,
            }

            #[demo(greeting = "hi")]
            #[demo(enabled = true)]
            record Target {}
        "#;
        let ir = build_ir(src);
        let target_def = ir
            .defs
            .iter()
            .find(|d| d.name.as_str() == "Target")
            .expect("Target def not found");
        let demo = &serde_json::Value::from(target_def.typed_attrs.get("demo").unwrap());
        assert_eq!(demo["greeting"], serde_json::json!("hi"));
        assert_eq!(demo["enabled"], serde_json::json!(true));
    }
}
