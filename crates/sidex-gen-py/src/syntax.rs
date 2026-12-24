//! Python syntax for names, literals, documentation, and generics.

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

/// The name of the Python attribute for `name`.
pub(crate) fn attr_name(name: &str) -> String {
    py_ident(&to_snake_case(name))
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
        format!(", Generic{}", subscript(vars))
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
}
