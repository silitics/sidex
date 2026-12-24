//! Typed attributes of the validation extension.
//!
//! The attributes are defined in [`lib/validate/schemas/attrs.sidex`](https://github.com/silitics/sidex/blob/main/crates/sidex-core/lib/validate/schemas/attrs.sidex).
//! Every source attribute `#[validate({ ... })]` is one [`Rule`]. Code
//! generators read the rules of a definition or field with [`rules`] and obtain
//! the expression to lower from [`Rule::parse`]. The command `sidex check`
//! reports invalid rules with [`check`].

mod generated;

use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;
use sidex_validate_expr::Expr;

pub use crate::generated::attrs as raw;

/// Name of the plugin in the typed attributes of the IR.
const PLUGIN: &str = "validate";

/// A validation rule attached to a definition or field.
#[derive(Clone, Debug)]
pub struct Rule {
    /// The expression as written between the braces of the attribute.
    pub source: String,
    /// Span of the expression.
    pub span: Option<ir::Span>,
    /// Message replacing the default one.
    pub message: Option<String>,
    /// Error code replacing the default one.
    pub code: Option<String>,
}

impl Rule {
    /// Parses and checks the rule's expression.
    pub fn parse(&self) -> Result<Expr> {
        let expr = sidex_validate_expr::parse(&self.source)
            .map_err(|error| self.invalid("expression", &error.to_string()))?;
        expr.check()
            .map_err(|error| self.invalid("rule", &error.to_string()))?;
        Ok(expr)
    }

    /// Creates an error for a rule that a generator cannot lower.
    pub fn unsupported(&self, reason: &str) -> Box<Diagnostic> {
        self.invalid("rule", reason)
    }

    /// Creates an error naming the invalid `part` of the attribute.
    fn invalid(&self, part: &str, reason: &str) -> Box<Diagnostic> {
        let source = self.source.trim();
        Box::new(
            Diagnostic::error(format!("Invalid `#[validate]` {part} `{source}`: {reason}"))
                .with_labeled_span(self.span.clone(), "in this rule"),
        )
    }
}

/// Reads the validation rules from the typed attributes of a definition or
/// field.
pub fn rules(typed_attrs: &ir::TypedAttrs) -> Result<Vec<Rule>> {
    // The rule records of all targets have the same fields.
    let rules = ir::decode_typed_attrs::<Vec<raw::FieldRule>>(typed_attrs, PLUGIN)?;
    Ok(rules
        .unwrap_or_default()
        .into_iter()
        .map(|rule| {
            Rule {
                source: rule.expr.text,
                span: rule.expr.span,
                message: rule.message,
                code: rule.code,
            }
        })
        .collect())
}

/// Reports every invalid validation rule of the user's definitions.
pub fn check(ir: &ir::Ir) {
    for def in ir.user_defs() {
        check_rules(&def.typed_attrs);
        if let ir::DefKind::RecordType(record) = &def.kind {
            for field in &record.fields {
                check_rules(&field.typed_attrs);
            }
        }
    }
}

fn check_rules(typed_attrs: &ir::TypedAttrs) {
    match rules(typed_attrs) {
        Ok(rules) => {
            for error in rules.iter().filter_map(|rule| rule.parse().err()) {
                error.emit();
            }
        }
        Err(error) => {
            error.emit();
        }
    }
}
