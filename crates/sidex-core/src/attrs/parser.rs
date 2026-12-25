//! Parser for attributes.
//!
//! The record of an attribute schema determines the arguments of an attribute. The type
//! of a field determines the syntax of the argument with the same name:
//!
//! | Type                  | Argument                                    |
//! | --------------------- | ------------------------------------------- |
//! | A record              | `name`, `name(…)`                           |
//! | A variant             | `name = case`                               |
//! | `core::attrs::TypeRef`| `name = path::to::Definition`               |
//! | `core::attrs::Tokens` | `name = { … }`, or `{ … }` without the name |
//! | `[Tokens]`            | `name = { … }`                              |
//! | `[string]`            | `name(item, …)`                             |
//! | `string`              | `name = "value"`, or `name = path`          |
//! | A number              | `name = 1`                                  |
//! | Any other type        | `name = value`, or `name` for `true`        |
//!
//! Only arguments for sequences can occur multiple times.
//!
//! The attribute `#[attr(name = "…")]` of a field changes the name of the argument. The
//! attribute `#[attr(string_literals)]` restricts the items of a `[string]` to literals.

use std::collections::BTreeMap;

use sidex::formats::json;
use sidex::types::JsonValue;
use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;
use sidex_ir::Builtin;
use sidex_ir::ImportTarget;
use sidex_ir::TypedAttrs;

use crate::attrs::registry::AttrTarget;
use crate::attrs::registry::PluginRegistry;
use crate::scope::Scope;

/// Parses the attributes of the items in a schema.
pub(crate) struct AttrParser<'a> {
    ir: &'a ir::Ir,
    registry: &'a PluginRegistry<'a>,
    /// The scope for resolving references to definitions.
    scope: &'a Scope<'a>,
}

/// The syntax of an argument.
enum ArgSyntax<'a> {
    Record(&'a ir::Def, &'a ir::RecordTypeDef),
    Variant(&'a ir::Def, &'a ir::VariantTypeDef),
    TypeRef,
    Tokens,
    TokensSequence,
    StringSequence,
    /// A single value, which is unrestricted if the type is not built in.
    Value(Option<Builtin>),
}

impl<'a> AttrParser<'a> {
    pub(crate) fn new(
        ir: &'a ir::Ir,
        registry: &'a PluginRegistry<'a>,
        scope: &'a Scope<'a>,
    ) -> Self {
        Self {
            ir,
            registry,
            scope,
        }
    }

    /// Parses the attributes of an item, keyed by plugin.
    ///
    /// Reports an error for plugins with invalid attributes, which the result omits.
    pub(crate) fn parse(&self, attrs: &'a [ir::Attr], target: AttrTarget) -> TypedAttrs {
        let mut by_plugin = BTreeMap::<_, Vec<_>>::new();
        for attr in attrs {
            if let ir::AttrKind::Path(plugin)
            | ir::AttrKind::List(ir::AttrList { path: plugin, .. })
            | ir::AttrKind::Assign(ir::AttrAssign { path: plugin, .. }) = &attr.kind
            {
                by_plugin.entry(plugin.as_str()).or_default().push(attr);
            }
        }
        let mut typed_attrs = TypedAttrs::new();
        for (plugin, attrs) in by_plugin {
            let Some(schema) = self.registry.get(plugin, target) else {
                if self.registry.contains(plugin) {
                    report_unsupported(plugin, target, attrs[0]);
                }
                continue;
            };
            let value = if schema.is_repeated {
                let values = attrs
                    .iter()
                    .map(|attr| self.parse_schema(&[attr], schema.def));
                values.collect::<Result<Vec<_>>>().map(JsonValue::from)
            } else {
                self.parse_schema(&attrs, schema.def)
            };
            match value {
                Ok(value) => {
                    typed_attrs.insert(plugin.to_owned(), value);
                }
                Err(diagnostic) => {
                    diagnostic.emit();
                }
            }
        }
        typed_attrs
    }

    /// Parses attributes of the same plugin into a single value.
    fn parse_schema(&self, attrs: &[&ir::Attr], schema: &'a ir::Def) -> Result<JsonValue> {
        let ir::DefKind::RecordType(record) = &schema.kind else {
            let message = format!(
                "The attribute schema `{}` must be a record.",
                schema.name.name
            );
            return Err(error(attrs[0], message));
        };
        self.parse_record(attrs, schema, record)
    }

    /// Parses the arguments of all `attrs` into a value of `record`.
    fn parse_record(
        &self,
        attrs: &[&ir::Attr],
        def: &ir::Def,
        record: &'a ir::RecordTypeDef,
    ) -> Result<JsonValue> {
        let mut values = Values::default();
        for attr in attrs {
            let args = match &attr.kind {
                ir::AttrKind::List(list) => &list.args[..],
                ir::AttrKind::Path(_) => &[],
                ir::AttrKind::Assign(_) | ir::AttrKind::Value(_) => {
                    let message = format!("Expected arguments between parentheses, not `{attr}`.");
                    return Err(error(attr, message));
                }
            };
            for arg in args {
                self.parse_arg(arg, def, record, &mut values)?;
            }
        }
        let mut fields = record.fields.iter();
        if let Some(field) = fields.find(|field| !field.is_optional && !values.contains(field)) {
            let message = format!("The argument `{}` is missing.", arg_name(field));
            return Err(error(attrs[0], message));
        }
        Ok(values.into_json())
    }

    fn parse_arg(
        &self,
        arg: &ir::Attr,
        def: &ir::Def,
        record: &'a ir::RecordTypeDef,
        values: &mut Values<'a>,
    ) -> Result<()> {
        let name = match &arg.kind {
            ir::AttrKind::Path(path) => path,
            ir::AttrKind::List(list) => &list.path,
            ir::AttrKind::Assign(assign) => &assign.path,
            ir::AttrKind::Value(value) => {
                let mut fields = record.fields.iter();
                let field =
                    fields.find(|field| matches!(self.arg_syntax(field), ArgSyntax::Tokens));
                let (Some(field), ir::AttrValue::Tokens(tokens)) = (field, value) else {
                    let message = format!("`{arg}` requires the name of an argument.");
                    return Err(error(arg, message));
                };
                return values.insert(arg, field, tokens_to_json(tokens));
            }
        };
        let Some(field) = record.fields.iter().find(|field| arg_name(field) == name) else {
            Diagnostic::warning(format!(
                "Unknown argument `{name}` for `{}`.",
                def.name.name
            ))
            .with_labeled_span(arg.span.clone(), "this argument is ignored")
            .emit();
            return Ok(());
        };
        match self.arg_syntax(field) {
            ArgSyntax::Record(def, record) => {
                values.insert(arg, field, self.parse_record(&[arg], def, record)?)
            }
            ArgSyntax::Variant(def, variant) => {
                values.insert(arg, field, parse_variant(arg, def, variant)?)
            }
            ArgSyntax::TypeRef => values.insert(arg, field, self.parse_type_ref(arg)?),
            ArgSyntax::Tokens => values.insert(arg, field, parse_tokens(arg)?),
            ArgSyntax::Value(builtin) => values.insert(arg, field, parse_value(arg, builtin)?),
            ArgSyntax::TokensSequence => {
                values.extend(field, [parse_tokens(arg)?]);
                Ok(())
            }
            ArgSyntax::StringSequence => {
                values.extend(field, parse_strings(arg, field)?);
                Ok(())
            }
        }
    }

    fn arg_syntax(&self, field: &ir::Field) -> ArgSyntax<'a> {
        let typ = self.ir.resolve_aliases(&field.typ);
        let ir::TypeKind::Instance(instance) = &typ.kind else {
            return ArgSyntax::Value(None);
        };
        let def = &self.ir[instance.def];
        match &def.kind {
            ir::DefKind::RecordType(record) => return ArgSyntax::Record(def, record),
            ir::DefKind::VariantType(variant) => return ArgSyntax::Variant(def, variant),
            _ => {}
        }
        if self.ir.builtin(def) == Some(Builtin::Sequence)
            && let Some(element) = self.ir.type_def(&instance.subst[0])
        {
            if self.is_core_attr(element, "Tokens") {
                return ArgSyntax::TokensSequence;
            }
            if self.ir.builtin(element) == Some(Builtin::String) {
                return ArgSyntax::StringSequence;
            }
        }
        if self.is_core_attr(def, "TypeRef") {
            ArgSyntax::TypeRef
        } else if self.is_core_attr(def, "Tokens") {
            ArgSyntax::Tokens
        } else {
            ArgSyntax::Value(self.ir.builtin(def))
        }
    }

    /// Whether `def` is the type `core::attrs::<name>`.
    fn is_core_attr(&self, def: &ir::Def, name: &str) -> bool {
        let schema = &self.ir[def.schema];
        schema.bundle == ir::STD_BUNDLE_IDX && schema.name == "attrs" && def.name.name == name
    }

    fn parse_type_ref(&self, arg: &ir::Attr) -> Result<JsonValue> {
        let path = expect_path(arg, "a type")?;
        let (is_absolute, relative_path) = match path.strip_prefix("::") {
            Some(relative_path) => (true, relative_path),
            None => (false, path),
        };
        let segments = relative_path.split("::").collect::<Vec<_>>();
        match self.scope.resolve(is_absolute, &segments) {
            Ok(ImportTarget::Def(def)) => Ok(to_json(&def)),
            Ok(_) => Err(error(arg, format!("`{path}` is not a type."))),
            Err(unresolved) => Err(Box::new(unresolved.into_diagnostic(arg.span.clone()))),
        }
    }
}

/// The values of the fields of a record.
#[derive(Default)]
struct Values<'a> {
    single: BTreeMap<&'a str, JsonValue>,
    sequences: BTreeMap<&'a str, Vec<JsonValue>>,
}

impl<'a> Values<'a> {
    /// Sets the value of a field to the value of `arg`.
    fn insert(&mut self, arg: &ir::Attr, field: &'a ir::Field, value: JsonValue) -> Result<()> {
        if self.single.insert(field.name.as_str(), value).is_some() {
            let name = arg_name(field);
            let message = format!("The argument `{name}` occurs more than once.");
            return Err(error(arg, message));
        }
        Ok(())
    }

    /// Adds items to the value of a field that is a sequence.
    fn extend(&mut self, field: &'a ir::Field, items: impl IntoIterator<Item = JsonValue>) {
        let sequence = self.sequences.entry(field.name.as_str()).or_default();
        sequence.extend(items);
    }

    fn contains(&self, field: &ir::Field) -> bool {
        let name = field.name.as_str();
        self.single.contains_key(name) || self.sequences.contains_key(name)
    }

    fn into_json(self) -> JsonValue {
        let sequences = self.sequences.into_iter();
        let mut values = self.single;
        values.extend(sequences.map(|(name, items)| (name, JsonValue::from(items))));
        values.into_iter().collect()
    }
}

/// Parses the case of a variant, which must not have a payload.
fn parse_variant(arg: &ir::Attr, def: &ir::Def, variant: &ir::VariantTypeDef) -> Result<JsonValue> {
    let path = expect_path(arg, "a case")?;
    let mut cases = variant.variants.iter();
    let Some(case) = cases.find(|case| case.name.name.eq_ignore_ascii_case(path)) else {
        let cases = variant.variants.iter().map(|case| case.name.as_str());
        return Err(error(
            arg,
            format!(
                "`{}` has no case `{path}`, but only: {}.",
                def.name.name,
                cases.collect::<Vec<_>>().join(", ")
            ),
        ));
    };
    if case.typ.is_some() {
        let message = format!("Attributes do not support `{path}` because it has a payload.");
        return Err(error(arg, message));
    }
    Ok(JsonValue::from(case.name.as_str()))
}

fn parse_tokens(arg: &ir::Attr) -> Result<JsonValue> {
    match &arg.kind {
        ir::AttrKind::Assign(ir::AttrAssign {
            value: ir::AttrValue::Tokens(tokens),
            ..
        }) => Ok(tokens_to_json(tokens)),
        _ => {
            Err(error(
                arg,
                "Expected a value between braces, `name = { … }`.",
            ))
        }
    }
}

/// Parses the items of a list, which is the value of `field`.
///
/// The syntax of the items is arbitrary, for instance, `attr(serde(transparent))`. The
/// attribute `#[attr(string_literals)]` restricts it to string literals.
fn parse_strings(arg: &ir::Attr, field: &ir::Field) -> Result<Vec<JsonValue>> {
    let ir::AttrKind::List(list) = &arg.kind else {
        return Err(error(arg, "Expected items between parentheses, `name(…)`."));
    };
    let requires_literals = field_options(field).any(
        |option| matches!(&option.kind, ir::AttrKind::Path(path) if path == "string_literals"),
    );
    let items = list.args.iter().map(|item| {
        match &item.kind {
            ir::AttrKind::Value(ir::AttrValue::String(value)) if requires_literals => {
                Ok(JsonValue::from(value.as_str()))
            }
            _ if requires_literals => Err(error(item, "Expected a string literal.")),
            _ => Ok(JsonValue::from(item.to_string())),
        }
    });
    items.collect()
}

/// Parses a single value, which must be of the type `builtin` if there is one.
fn parse_value(arg: &ir::Attr, builtin: Option<Builtin>) -> Result<JsonValue> {
    let value = match &arg.kind {
        ir::AttrKind::Path(_) => JsonValue::Bool(true),
        ir::AttrKind::Assign(assign) => {
            match &assign.value {
                ir::AttrValue::Bool(value) => JsonValue::from(*value),
                ir::AttrValue::Number(number) => {
                    json::from_str(number).unwrap_or_else(|_| JsonValue::from(number.as_str()))
                }
                ir::AttrValue::String(value) | ir::AttrValue::Path(value) => {
                    JsonValue::from(value.as_str())
                }
                ir::AttrValue::Tokens(tokens) => tokens_to_json(tokens),
            }
        }
        _ => return Err(error(arg, "Expected a value, `name = value`.")),
    };
    let (is_valid, expected) = match builtin {
        Some(Builtin::String) => (value.as_str().is_some(), "a string"),
        Some(Builtin::Bool) => (value.as_bool().is_some(), "`true` or `false`"),
        Some(builtin) if builtin.is_number() => (value.as_number().is_some(), "a number"),
        _ => (true, "a value"),
    };
    if !is_valid {
        return Err(error(arg, format!("Expected {expected}, `name = value`.")));
    }
    Ok(value)
}

/// Returns the path of an argument `name = path`.
fn expect_path<'a>(arg: &'a ir::Attr, expected: &str) -> Result<&'a str> {
    match &arg.kind {
        ir::AttrKind::Assign(ir::AttrAssign {
            value: ir::AttrValue::Path(path),
            ..
        }) => Ok(path),
        _ => Err(error(arg, format!("Expected {expected}, `name = path`."))),
    }
}

fn tokens_to_json(tokens: &ir::TokensValue) -> JsonValue {
    to_json(tokens)
}

fn to_json<T: sidex::Encode>(value: &T) -> JsonValue {
    json::to_value(value).expect("the intermediate representation should have a JSON form")
}

/// The name of the argument for `field`.
fn arg_name(field: &ir::Field) -> &str {
    let mut names = field_options(field).filter_map(|option| {
        match &option.kind {
            ir::AttrKind::Assign(ir::AttrAssign {
                path,
                value: ir::AttrValue::String(name),
            }) if path == "name" => Some(name.as_str()),
            _ => None,
        }
    });
    names.next().unwrap_or(field.name.as_str())
}

/// The arguments of the attributes `#[attr(…)]` of `field`.
fn field_options(field: &ir::Field) -> impl Iterator<Item = &ir::Attr> {
    let options = field.attrs.iter().filter_map(|attr| {
        match &attr.kind {
            ir::AttrKind::List(list) if list.path == "attr" => Some(&list.args),
            _ => None,
        }
    });
    options.flatten()
}

/// Reports attributes of a plugin for an item that it has no attributes for.
fn report_unsupported(plugin: &str, target: AttrTarget, attr: &ir::Attr) {
    let message = format!("`{plugin}` does not apply to {}.", target.plural());
    Diagnostic::warning(message)
        .with_labeled_span(attr.span.clone(), "this attribute is ignored")
        .emit();
}

fn error(attr: &ir::Attr, message: impl Into<String>) -> Box<Diagnostic> {
    let diagnostic = Diagnostic::error(message);
    Box::new(diagnostic.with_labeled_span(attr.span.clone(), "invalid attribute"))
}
