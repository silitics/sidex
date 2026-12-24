//! Python syntax for names, literals, documentation, and generics.

use std::collections::BTreeSet;

use sidex_attrs_api::render_doc_prelude;
use sidex_attrs_api::render_group_prelude;
use sidex_attrs_api::stability_of;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_gen::rename::to_snake_case;

/// The Python identifier for `name`, which ends with `_` if the name is a
/// keyword.
pub(crate) fn py_ident(name: &str) -> String {
    match name {
        "False" | "None" | "True" | "and" | "as" | "assert" | "async" | "await" | "break"
        | "class" | "continue" | "def" | "del" | "elif" | "else" | "except" | "finally" | "for"
        | "from" | "global" | "if" | "import" | "in" | "is" | "lambda" | "nonlocal" | "not"
        | "or" | "pass" | "raise" | "return" | "try" | "while" | "with" | "yield" => {
            format!("{name}_")
        }
        _ => name.to_owned(),
    }
}

/// The name of the class or type alias for `def`.
///
/// It ends with `_` if it is a keyword or would hide a name that generated
/// modules use.
pub(crate) fn def_name(def: &ir::Def) -> String {
    let name = def.name.as_str();
    if is_used_by_generated_code(name) {
        format!("{name}_")
    } else {
        py_ident(name)
    }
}

/// Allocates distinct names for the attributes of a class.
pub(crate) struct AttrNames {
    taken: BTreeSet<String>,
}

impl AttrNames {
    /// Creates an allocator that avoids the given names.
    pub(crate) fn new(taken: impl IntoIterator<Item = String>) -> Self {
        Self {
            taken: taken.into_iter().collect(),
        }
    }

    /// Allocates the name for `name`, which is an arbitrary string.
    pub(crate) fn allocate(&mut self, name: &str) -> String {
        self.allocate_avoiding(name, &BTreeSet::new())
    }

    /// Allocates the name for `name`, which is an arbitrary string, and avoids the names
    /// in `avoided`.
    ///
    /// The name ends with as many `_` as necessary to make it distinct.
    pub(crate) fn allocate_avoiding(&mut self, name: &str, avoided: &BTreeSet<&str>) -> String {
        let is_part = |c: char| c.is_alphanumeric() || c == '_';
        let name = to_snake_case(&name.replace(|c| !is_part(c), "_"));
        // Pydantic ignores attributes with a leading underscore.
        let name = name.trim_start_matches('_');
        let mut name = if name.starts_with(|c: char| c.is_alphabetic()) {
            py_ident(name)
        } else {
            format!("field_{name}")
        };
        while is_used_by_generated_classes(&name)
            || self.taken.contains(&name)
            || avoided.contains(name.as_str())
        {
            name.push('_');
        }
        self.taken.insert(name.clone());
        name
    }
}

/// Whether an attribute called `name` would hide something that the class with the
/// attribute uses, for instance, in annotations.
fn is_used_by_generated_classes(name: &str) -> bool {
    matches!(
        name,
        "bool" | "dict" | "float" | "list" | "model_config" | "pydantic" | "str"
    )
}

/// Whether generated modules use `name` for something else than a definition.
fn is_used_by_generated_code(name: &str) -> bool {
    matches!(
        name,
        "bool"
            | "classmethod"
            | "dict"
            | "float"
            | "frozenset"
            | "list"
            | "object"
            | "pydantic"
            | "pydantic_core"
            | "str"
            | "type"
    )
}

/// The string literal for `value`.
pub(crate) fn string_literal(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r");
    format!("\"{escaped}\"")
}

/// The arguments in square brackets, or nothing if there are none.
pub(crate) fn subscript<S: AsRef<str>>(args: &[S]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let args = args.iter().map(S::as_ref).collect::<Vec<_>>();
    format!("[{}]", args.join(", "))
}

/// The trailing base class making a class generic over `vars`, or nothing if
/// there are none.
pub(crate) fn generic_base(vars: &[&str]) -> String {
    if vars.is_empty() {
        String::new()
    } else {
        format!(", _typing.Generic{}", subscript(vars))
    }
}

/// The names of the type variables of `def`.
pub(crate) fn type_vars(def: &ir::Def) -> Vec<&str> {
    def.vars.iter().map(|var| var.name.as_str()).collect()
}

/// The documentation of a definition as comments, one for each line.
pub(crate) fn doc_comment(unit: &ir::Ir, def: &ir::Def) -> Result<Vec<Code>> {
    let text = def_doc_text(unit, def)?;
    Ok(text.lines().map(|line| quote!("# @line")).collect())
}

/// The documentation of a definition as docstring, if there is any.
pub(crate) fn docstring(unit: &ir::Ir, def: &ir::Def) -> Result<Option<Code>> {
    let text = def_doc_text(unit, def)?;
    Ok((!text.is_empty()).then(|| Code::from(docstring_literal(&text))))
}

/// The documentation of an item from its documentation comment and lifecycle
/// attributes.
pub(crate) fn doc_text(typed_attrs: &ir::TypedAttrs, docs: &str) -> Result<String> {
    let prelude = render_doc_prelude(&stability_of(typed_attrs)?);
    Ok(format!("{prelude}{}", docs.trim()).trim_end().to_owned())
}

fn def_doc_text(unit: &ir::Ir, def: &ir::Def) -> Result<String> {
    let groups = render_group_prelude(unit, def);
    let docs = def.docs.as_deref().unwrap_or_default();
    doc_text(&def.typed_attrs, &format!("{groups}{docs}"))
}

fn docstring_literal(text: &str) -> String {
    let mut escaped = text.replace('\\', "\\\\").replace("\"\"\"", "\\\"\\\"\\\"");
    // A quote right before the closing quotes would end the docstring early.
    if escaped.ends_with('"') {
        escaped.insert(escaped.len() - 1, '\\');
    }
    format!("\"\"\"{escaped}\"\"\"")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::AttrNames;
    use super::docstring_literal;

    /// Backslashes, triple quotes, and a final quote do not end the docstring.
    #[test]
    fn docstrings_escape_their_content() {
        for (text, literal) in [
            (r"a \ b", r#""""a \\ b""""#),
            (r#"a """ b"#, r#""""a \"\"\" b""""#),
            (
                r#"the signal "no replica.""#,
                r#""""the signal "no replica.\"""""#,
            ),
        ] {
            assert_eq!(docstring_literal(text), literal);
        }
    }

    /// Attributes have valid and distinct names that Pydantic does not ignore.
    #[test]
    fn attribute_names() {
        let mut names = AttrNames::new(["payload".to_owned()]);
        for (name, allocated) in [
            ("avoided", "avoided_"),
            ("userName", "user_name"),
            ("user_name", "user_name_"),
            ("payload", "payload_"),
            ("class", "class_"),
            ("list", "list_"),
            ("model_config", "model_config_"),
            ("@type", "type"),
            ("object", "object"),
            ("_id", "id"),
            ("1st", "field_1_st"),
            ("", "field_"),
        ] {
            let avoided = BTreeSet::from(["avoided"]);
            assert_eq!(names.allocate_avoiding(name, &avoided), allocated, "{name}");
        }
    }
}
