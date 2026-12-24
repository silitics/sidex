//! Types of the [OpenAPI](https://spec.openapis.org/oas/v3.1.0) specification,
//! generated with Sidex.
//!
//! [`OpenApi`] is the root of a document. The module [`schema`] contains the
//! types of JSON Schema that it builds on.

mod generated;

pub use generated::openapi::*;
use sidex::types::Map;
pub use sidex_types_json_schema as schema;

impl Markdown {
    pub fn new(string: String) -> Self {
        Self(string)
    }
}

impl Responses {
    pub fn new(map: impl Into<Map<String, MaybeRef<Response>>>) -> Self {
        Self(map.into())
    }
}

impl Paths {
    pub fn new(map: impl Into<Map<String, PathItem>>) -> Self {
        Self(map.into())
    }
}

#[cfg(test)]
mod tests {
    use sidex::formats::json;

    use super::Components;
    use super::MaybeRef;

    /// References are distinguished from values with only optional fields.
    #[test]
    fn references() {
        let source = r##"{"headers":{"Limit":{"$ref":"#/components/headers/Limit"},"Page":{"required":true}}}"##;
        let components: Components = json::from_str(source).unwrap();
        let headers = components.headers.as_ref().unwrap();
        assert!(matches!(headers["Limit"], MaybeRef::Reference(_)));
        assert!(matches!(headers["Page"], MaybeRef::Value(_)));
        assert_eq!(json::to_string(&components).unwrap(), source);
    }
}
