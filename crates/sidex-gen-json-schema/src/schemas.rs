//! Constructors for the schemas of JSON representations.

use sidex::types::Map;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_types_json_schema::Any;
use sidex_types_json_schema::ObjectKeywords;
use sidex_types_json_schema::Schema;
use sidex_types_json_schema::SchemaObject;
use sidex_types_json_schema::SubschemaKeywords;
use sidex_types_json_schema::Type;

/// Schema admitting objects with the given keywords.
pub(crate) fn object(keywords: ObjectKeywords) -> SchemaObject {
    SchemaObject::new()
        .with_allowed_types(Some(Type::Object.into()))
        .with_object_keywords(Box::new(keywords))
}

/// Schema admitting no values.
pub(crate) fn never() -> SchemaObject {
    let any = Box::new(Schema::Bool(true));
    SchemaObject::new()
        .with_subschema_keywords(Box::new(SubschemaKeywords::new().with_not(Some(any))))
}

/// Schema admitting only the string `value`.
pub(crate) fn constant(value: &str) -> SchemaObject {
    SchemaObject::new().with_allowed_value(Some(Any::from(value)))
}

/// Schema admitting values that match at least one of the given schemas.
pub(crate) fn any_of(schemas: Vec<Schema>) -> SchemaObject {
    SchemaObject::new().with_subschema_keywords(Box::new(
        SubschemaKeywords::new().with_any_of(Some(schemas)),
    ))
}

/// Schema admitting objects whose only field is the payload of the case `name`.
pub(crate) fn externally_tagged(name: &str, payload: SchemaObject) -> SchemaObject {
    object(
        ObjectKeywords::new()
            .with_properties(Some(Map::from_iter([(name.to_owned(), payload.into())])))
            .with_required(Some(vec![name.to_owned()]))
            .with_additional_properties(Some(Box::new(Schema::Bool(false)))),
    )
}

/// Schema admitting objects with the field `tag` naming the case and, optionally,
/// a field with the given name and schema for the payload.
pub(crate) fn tagged(tag: &str, name: &str, content: Option<(&str, SchemaObject)>) -> SchemaObject {
    let fields = std::iter::once((tag, constant(name))).chain(content);
    let (required, properties) = fields
        .map(|(field, schema)| (field.to_owned(), (field.to_owned(), schema.into())))
        .unzip::<_, _, Vec<_>, Map<_, _>>();
    object(
        ObjectKeywords::new()
            .with_properties(Some(properties))
            .with_required(Some(required)),
    )
}

/// Adds the field `tag` naming the case to the schema of a record payload.
///
/// Fails if the payload has a field with the same name.
pub(crate) fn merge_tag(tag: &str, name: &str, mut payload: SchemaObject) -> Result<SchemaObject> {
    let mut properties = Map::from_iter([(tag.to_owned(), constant(name).into())]);
    let mut required = vec![tag.to_owned()];
    let keywords = &mut payload.object_keywords;
    for (field, schema) in keywords.properties.take().into_iter().flatten() {
        if field == tag {
            return Err(Box::new(Diagnostic::error(format!(
                "The payload of case `{name}` has a field with the name `{tag}` of the tag."
            ))));
        }
        properties.insert(field, schema);
    }
    required.extend(keywords.required.take().into_iter().flatten());
    keywords.set_properties(Some(properties));
    keywords.set_required(Some(required));
    Ok(payload)
}
