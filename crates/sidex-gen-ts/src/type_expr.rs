//! Construction of TypeScript types and literals.

use sidex_attrs_json::types::JsonType;
use sidex_codegen::Code;
use sidex_codegen::ToCode;
use sidex_codegen::quote;

/// Returns the TypeScript name for a definition or type variable.
///
/// It ends with `_` if TypeScript reserves the name.
pub fn ts_ident(name: &str) -> String {
    let suffix = if RESERVED_NAMES.contains(&name) {
        "_"
    } else {
        ""
    };
    format!("{name}{suffix}")
}

/// Names that a module cannot define as a constant and type.
const RESERVED_NAMES: &[&str] = &[
    "any",
    "arguments",
    "await",
    "bigint",
    "boolean",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "eval",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "never",
    "new",
    "null",
    "number",
    "object",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "static",
    "string",
    "super",
    "switch",
    "symbol",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "undefined",
    "unknown",
    "var",
    "void",
    "while",
    "with",
    "yield",
];

/// A TypeScript type expression.
#[derive(Clone)]
pub struct TypeExpr(pub Code);

impl TypeExpr {
    /// A reference to a type without arguments.
    pub fn name(name: &str) -> Self {
        Self(Code::from(name))
    }

    /// The type `unknown` of values without any constraint.
    ///
    /// In contrast to `any`, it forces narrowing before use.
    pub fn unknown() -> Self {
        Self::name("unknown")
    }

    /// A union of `types`, which has no values if there are none.
    pub fn union(types: impl IntoIterator<Item = Self>) -> Self {
        let types = types.into_iter().collect::<Vec<_>>();
        if types.is_empty() {
            return Self::name("never");
        }
        Self(quote!("(@(@types) | +)"))
    }

    /// An intersection of `types`.
    pub fn intersection(types: impl IntoIterator<Item = Self>) -> Self {
        let types = types.into_iter().collect::<Vec<_>>();
        Self(quote!("(@(@types) & +)"))
    }

    /// An array with elements of this type.
    pub fn array(&self) -> Self {
        Self(quote!("@self[]"))
    }

    /// Whether the expression consists of the given name.
    pub(crate) fn is_name(&self, name: &str) -> bool {
        self.0.to_string() == name
    }
}

impl From<JsonType> for TypeExpr {
    fn from(typ: JsonType) -> Self {
        match typ {
            JsonType::Null => Self::name("null"),
            JsonType::Boolean => Self::name("boolean"),
            JsonType::Number => Self::name("number"),
            JsonType::String => Self::name("string"),
            JsonType::Array => Self::unknown().array(),
            // The schema may define a type called `Record`.
            JsonType::Object => Self::name("{ [key: string]: unknown }"),
            JsonType::Any => Self::unknown(),
        }
    }
}

impl ToCode for TypeExpr {
    fn to_code(&self) -> Code {
        self.0.clone()
    }
}

/// Renders a string literal.
pub fn string_literal(value: &str) -> String {
    let mut literal = String::with_capacity(value.len() + 2);
    literal.push('"');
    for ch in value.chars() {
        match ch {
            '"' => literal.push_str("\\\""),
            '\\' => literal.push_str("\\\\"),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            _ => literal.push(ch),
        }
    }
    literal.push('"');
    literal
}
