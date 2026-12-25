//! Lowering of validation rules to TypeScript statements.
//!
//! Every statement merges the outcome of a rule into the variable `__report`.
//! Comparisons of a value or a size with numbers call a runtime function per
//! bound, for example `minInclusive`, which reports a code naming the violated
//! bound. Other comparisons are evaluated as a whole. The outcomes are the same
//! as those of the module `validation` of the Rust runtime.

use sidex_attrs_json::field_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_validate::Rule;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_gen::ir::Builtin;
use sidex_validate_expr::CmpOp;
use sidex_validate_expr::Expr;
use sidex_validate_expr::Operand;

use super::pattern;
use crate::type_expr::string_literal;

/// The value that rules apply to.
pub struct Subject<'a> {
    pub unit: &'a ir::Ir,
    /// Expression evaluating to the value.
    pub value: &'a str,
    /// Expression evaluating to the path of the value.
    pub path: &'a str,
    /// Type of the value.
    pub typ: &'a ir::Type,
}

/// Generates the statements enforcing `rules` for `subject`.
pub fn lower_rules(rules: &[Rule], subject: &Subject) -> Result<Code> {
    let statements = rules
        .iter()
        .map(|rule| lower_rule(rule, subject))
        .collect::<Result<Vec<_>>>()?;
    Ok(quote!("@(@statements)*"))
}

fn lower_rule(rule: &Rule, subject: &Subject) -> Result<Code> {
    let checks = match rule.parse()? {
        Expr::Compare { operands, ops } => {
            let terms = operands.iter().map(|operand| subject.term(operand));
            let terms = terms.collect::<Result<Vec<_>>>();
            terms.map(|terms| {
                lower_bounds(&terms, &ops).unwrap_or_else(|| vec![lower_comparison(&terms, &ops)])
            })
        }
        Expr::Matches { operand, pattern } => {
            lower_matches(subject, &operand, &pattern).map(|check| vec![check])
        }
    };
    let checks = checks.map_err(|error| rule.error(error.message()))?;
    let message = match &rule.message {
        Some(message) => string_literal(message),
        None => "null".to_owned(),
    };
    let path = subject.path;
    let statements = checks.iter().map(|check| {
        let Check { function, args, .. } = check;
        let code = string_literal(rule.code.as_deref().unwrap_or(check.code));
        let condition = match &check.present {
            Some(value) => format!("if ({value} !== undefined && {value} !== null) "),
            None => String::new(),
        };
        format!(
            "{condition}__report.merge(__validate.{function}({args}, {code}, {message}, {path}));\n"
        )
    });
    Ok(Code::from(statements.collect::<String>()))
}

/// A call of a function of the package `@sidex/validate`.
struct Check {
    function: &'static str,
    /// The arguments that are specific to the function.
    args: String,
    /// The default code of a violation.
    code: &'static str,
    /// Expression evaluating to a value that may be absent, in which case the
    /// check does not apply.
    present: Option<String>,
}

/// An operand of a comparison or call.
struct Term {
    /// Expression evaluating to the operand.
    value: String,
    kind: TermKind,
    /// Expression evaluating to a value that may be absent and that `value`
    /// depends on.
    present: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TermKind {
    /// The validated value.
    Value,
    /// The number of characters, bytes, items, or entries of a value.
    Size,
    /// A field of the validated value.
    Field,
    Number,
    String,
}

/// Lowers a comparison chain to one check per operator.
///
/// Returns `None` unless every operator compares the value or a size with a
/// number.
fn lower_bounds(terms: &[Term], ops: &[CmpOp]) -> Option<Vec<Check>> {
    let bounds = terms.iter().zip(ops).zip(&terms[1..]);
    let bounds = bounds.map(|((left, op), right)| {
        if right.kind == TermKind::Number {
            lower_bound(left, *op, right)
        } else if left.kind == TermKind::Number {
            lower_bound(right, op.flip(), left)
        } else {
            None
        }
    });
    bounds.collect()
}

/// Lowers the comparison of `term` with the number `bound`.
fn lower_bound(term: &Term, op: CmpOp, bound: &Term) -> Option<Check> {
    let (function, value_code, size_code) = match op {
        CmpOp::Lt => ("maxExclusive", "max", "max_size"),
        CmpOp::Le => ("maxInclusive", "max", "max_size"),
        CmpOp::Eq => ("eq", "eq", "eq_size"),
        CmpOp::Ne => ("ne", "ne", "ne_size"),
        CmpOp::Ge => ("minInclusive", "min", "min_size"),
        CmpOp::Gt => ("minExclusive", "min", "min_size"),
    };
    let code = match term.kind {
        TermKind::Value => value_code,
        TermKind::Size => size_code,
        TermKind::Field | TermKind::Number | TermKind::String => return None,
    };
    Some(Check {
        function,
        args: format!("{}, {}", term.value, bound.value),
        code,
        present: term.present.clone(),
    })
}

/// Lowers a comparison chain to a single check.
fn lower_comparison(terms: &[Term], ops: &[CmpOp]) -> Check {
    let values = terms.iter().map(|term| {
        match &term.present {
            // The runtime ignores comparisons with absent values.
            Some(present) => {
                format!("({present} == null ? null : {})", term.value)
            }
            None => term.value.clone(),
        }
    });
    let ops = ops.iter().map(|op| format!("\"{op}\""));
    Check {
        function: "check",
        args: format!(
            "__validate.holds([{}], [{}])",
            values.collect::<Vec<_>>().join(", "),
            ops.collect::<Vec<_>>().join(", "),
        ),
        code: "invalid",
        present: None,
    }
}

fn lower_matches(subject: &Subject, operand: &Operand, pattern: &str) -> Result<Check> {
    let member = match operand {
        Operand::Member(path) => subject.member(path)?,
        _ => subject.root(),
    };
    let pattern = pattern::translate(pattern).map_err(Diagnostic::error)?;
    Ok(Check {
        function: "regexMatch",
        args: format!("{}, {}", member.value, string_literal(&pattern)),
        code: "regex",
        present: member.is_optional.then_some(member.value),
    })
}

/// A value that is part of the validated value.
struct Member {
    /// Expression evaluating to the value.
    value: String,
    typ: ir::Type,
    /// Whether the value may be absent.
    is_optional: bool,
}

impl Subject<'_> {
    fn term(&self, operand: &Operand) -> Result<Term> {
        let literal = |value, kind| {
            Term {
                value,
                kind,
                present: None,
            }
        };
        match operand {
            Operand::Number(number) => Ok(literal(lower_number(number), TermKind::Number)),
            Operand::String(string) => Ok(literal(string_literal(string), TermKind::String)),
            Operand::Value => {
                let value = self.numeric(self.root());
                Ok(literal(value, TermKind::Value))
            }
            Operand::Member(path) => {
                if let Some((last, parents)) = path.split_last()
                    && last == "size"
                    && let member = self.member(parents)?
                    && self.unit.wrapped_record(&member.typ).is_none()
                {
                    return Ok(Term {
                        value: self.size(&member)?,
                        kind: TermKind::Size,
                        present: member.is_optional.then_some(member.value),
                    });
                }
                let member = self.member(path)?;
                Ok(literal(self.numeric(member), TermKind::Field))
            }
        }
    }

    fn root(&self) -> Member {
        Member {
            value: format!("({} as any)", self.value),
            typ: self.typ.clone(),
            is_optional: false,
        }
    }

    /// Accesses the member with the given names in the schema.
    fn member(&self, path: &[String]) -> Result<Member> {
        let mut member = self.root();
        for name in path {
            let Some(instance) = self.unit.wrapped_record(&member.typ) else {
                return Err(unsupported(&format!("the member `{name}`")));
            };
            let def = &self.unit[instance.def];
            let field = match &def.kind {
                ir::DefKind::RecordType(record) => {
                    let mut fields = record.fields.iter();
                    fields.find(|field| field.name.as_str() == name)
                }
                _ => None,
            };
            let Some(field) = field else {
                let record = def.name.as_str();
                let message = format!("The record `{record}` has no field `{name}`.");
                return Err(Box::new(Diagnostic::error(message)));
            };
            let attrs = field_attrs(field)?;
            let value = if attrs.inline {
                member.value
            } else {
                let json_name = record_type_attrs(def)?.field_name(field, &attrs);
                let chain = if member.is_optional { "?." } else { "" };
                format!("{}{chain}[{}]", member.value, string_literal(&json_name))
            };
            member = Member {
                value,
                typ: field.typ.substitute(&instance.subst),
                is_optional: member.is_optional || field.is_optional,
            };
        }
        Ok(member)
    }

    /// Reads the size of `member`.
    fn size(&self, member: &Member) -> Result<String> {
        let function = match self.builtin(&member.typ) {
            Some(Builtin::String) => "charCount",
            Some(Builtin::Bytes) => "byteCount",
            Some(Builtin::Sequence) => "itemCount",
            Some(Builtin::Map) => "entryCount",
            _ => return Err(unsupported("the size of this type")),
        };
        Ok(format!("__validate.{function}({})", member.value))
    }

    /// Reads `member` for a comparison.
    ///
    /// The JSON representation of 64-bit integers and non-finite floats is a string.
    fn numeric(&self, member: Member) -> String {
        if self.builtin(&member.typ).is_some_and(Builtin::is_number) {
            format!("__validate.numeric({})", member.value)
        } else {
            member.value
        }
    }

    /// The builtin that `typ` denotes after resolving aliases and wrappers.
    fn builtin(&self, typ: &ir::Type) -> Option<Builtin> {
        let typ = self.unit.resolve_aliases(typ);
        let ir::TypeKind::Instance(instance) = &typ.kind else {
            return None;
        };
        let def = &self.unit[instance.def];
        match &def.kind {
            ir::DefKind::WrapperType(wrapper) => {
                self.builtin(&wrapper.wrapped.substitute(&instance.subst))
            }
            _ => self.unit.builtin(def),
        }
    }
}

fn unsupported(what: &str) -> Box<Diagnostic> {
    let message = format!("TypeScript validators do not support {what}.");
    Box::new(Diagnostic::error(message))
}

/// Renders a number, using a `bigint` for integers that are not safe to
/// represent as a `number`.
fn lower_number(number: &str) -> String {
    const MAX_SAFE_INTEGER: u128 = (1 << 53) - 1;
    match number.parse::<i128>() {
        Ok(value) if value.unsigned_abs() > MAX_SAFE_INTEGER => format!("{number}n"),
        _ => number.to_owned(),
    }
}
