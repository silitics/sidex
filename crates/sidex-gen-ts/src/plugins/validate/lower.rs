//! Lowering of validation rules to TypeScript statements.
//!
//! Every statement merges the outcome of a rule into the variable `__report`.
//! Comparisons with numbers call a runtime function per bound, for example
//! `minInclusive`, which reports a code naming the violated bound. Other
//! comparisons are evaluated as a whole.

use std::collections::HashMap;

use sidex_attrs_json::field_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_validate::Rule;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_validate_expr::CmpOp;
use sidex_validate_expr::Expr;
use sidex_validate_expr::Literal;

use crate::type_expr::string_literal;

/// The value that rules apply to.
pub struct Subject<'a> {
    /// Expression evaluating to the value.
    pub value: &'a str,
    /// Expression evaluating to the path of the value.
    pub path: &'a str,
    /// Kind of the value.
    pub kind: &'a ValueKind,
}

/// The kind of a value, which determines how rules read it.
pub enum ValueKind {
    String,
    Bytes,
    Number,
    Sequence,
    Map,
    Record(Fields),
    Other,
}

/// The fields of a record, keyed by their name in the schema.
pub type Fields = HashMap<String, Field>;

/// A field that rules of the enclosing record can refer to.
pub struct Field {
    /// Name of the field in the JSON representation.
    pub json_name: String,
    /// Whether the field is a number.
    pub is_number: bool,
}

impl ValueKind {
    /// Determines the kind of values of the type `typ`.
    pub fn of(unit: &ir::Ir, typ: &ir::Type) -> Result<Self> {
        let Some(def) = unwrapped_def(unit, typ) else {
            return Ok(Self::Other);
        };
        if let ir::DefKind::RecordType(record) = &def.kind {
            return Self::record(unit, def, record);
        }
        Ok(match unit.builtin(def) {
            Some(ir::Builtin::String) => Self::String,
            Some(ir::Builtin::Bytes) => Self::Bytes,
            Some(ir::Builtin::Sequence) => Self::Sequence,
            Some(ir::Builtin::Map) => Self::Map,
            Some(builtin) if builtin.is_number() => Self::Number,
            _ => Self::Other,
        })
    }

    /// The kind of values of the record type `def`.
    pub fn record(unit: &ir::Ir, def: &ir::Def, record: &ir::RecordTypeDef) -> Result<Self> {
        let attrs = record_type_attrs(def)?;
        let fields = record.fields.iter().map(|field| {
            let builtin = unwrapped_def(unit, &field.typ).and_then(|def| unit.builtin(def));
            let field_kind = Field {
                json_name: attrs.field_name(field, &field_attrs(field)?),
                is_number: builtin.is_some_and(ir::Builtin::is_number),
            };
            Ok((field.name.as_str().to_owned(), field_kind))
        });
        Ok(Self::Record(fields.collect::<Result<_>>()?))
    }
}

/// The definition of `typ` after resolving aliases and wrappers, or `None` if `typ` is a
/// type variable.
fn unwrapped_def<'ir>(unit: &'ir ir::Ir, typ: &ir::Type) -> Option<&'ir ir::Def> {
    let def = unit.type_def(typ)?;
    match &def.kind {
        ir::DefKind::WrapperType(wrapper) => unwrapped_def(unit, &wrapper.wrapped),
        _ => Some(def),
    }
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
    let expr = rule.parse()?;
    let statement = |check: &str, default_code: &str| {
        let code = string_literal(rule.code.as_deref().unwrap_or(default_code));
        let message = match &rule.message {
            Some(message) => string_literal(message),
            None => "null".to_owned(),
        };
        format!(
            "__report.merge(__validate.{check}, {code}, {message}, {}));\n",
            subject.path
        )
    };
    let statements = match &expr {
        Expr::Compare { operands, ops } => {
            if let Some(bounds) = lower_bounds(operands, ops, subject) {
                Some(
                    bounds
                        .iter()
                        .map(|bound| statement(&bound.check, bound.code))
                        .collect(),
                )
            } else {
                lower_comparison(operands, ops, subject).map(|check| statement(&check, "invalid"))
            }
        }
        Expr::Call { name, args } if name == "matches" => {
            lower_matches(args, subject).map(|check| statement(&check, "regex"))
        }
        _ => None,
    };
    Ok(Code::from(statements.unwrap_or_else(|| {
        let source = rule.source.replace('\\', "\\\\").replace('"', "\\\"");
        format!("/* unsupported rule `{source}` */\n")
    })))
}

/// A check of one bound, without its closing arguments.
struct Bound {
    check: String,
    code: &'static str,
}

/// Lowers a comparison chain to one check per operator.
///
/// Returns `None` unless every operator compares a measurable quantity with a
/// number.
fn lower_bounds(operands: &[Expr], ops: &[CmpOp], subject: &Subject) -> Option<Vec<Bound>> {
    operands
        .iter()
        .zip(ops)
        .zip(&operands[1..])
        .map(|((left, op), right)| {
            if let Some(quantity) = Quantity::new(left, subject)
                && let Expr::Lit(Literal::Number(number)) = right
            {
                Some(quantity.bound(*op, number))
            } else if let Some(quantity) = Quantity::new(right, subject)
                && let Expr::Lit(Literal::Number(number)) = left
            {
                Some(quantity.bound(op.flip(), number))
            } else {
                None
            }
        })
        .collect()
}

/// A numeric property of the validated value.
struct Quantity {
    /// Expression evaluating to the quantity.
    value: String,
    kind: QuantityKind,
}

enum QuantityKind {
    /// The value itself.
    Value,
    /// The number of characters, bytes, items, or entries.
    Size,
    /// A field of the value.
    Field,
}

impl Quantity {
    /// The quantity that `expr` denotes.
    fn new(expr: &Expr, subject: &Subject) -> Option<Self> {
        let value = subject.value;
        match expr {
            Expr::Underscore => {
                Some(Self {
                    value: subject.read(),
                    kind: QuantityKind::Value,
                })
            }
            Expr::Member { path } if path.len() == 1 && path[0] == "size" => {
                let value = match subject.kind {
                    ValueKind::String => {
                        format!("__validate.charCount({value} as unknown as string)")
                    }
                    ValueKind::Bytes => {
                        format!("__validate.byteCount({value} as unknown as string)")
                    }
                    ValueKind::Sequence => {
                        format!("__validate.itemCount({value} as unknown as readonly unknown[])")
                    }
                    ValueKind::Map => {
                        format!(
                            "__validate.entryCount({value} as unknown as Record<string, unknown>)"
                        )
                    }
                    _ => return None,
                };
                Some(Self {
                    value,
                    kind: QuantityKind::Size,
                })
            }
            Expr::Member { path }
                if path.len() == 1 && matches!(subject.kind, ValueKind::Record(_)) =>
            {
                Some(Self {
                    value: subject.read_field(&path[0]),
                    kind: QuantityKind::Field,
                })
            }
            _ => None,
        }
    }

    /// Compares the quantity with `number`.
    fn bound(&self, op: CmpOp, number: &str) -> Bound {
        let (function, value_code, size_code) = match op {
            CmpOp::Lt => ("maxExclusive", "max", "max_size"),
            CmpOp::Le => ("maxInclusive", "max", "max_size"),
            CmpOp::Eq => ("eq", "eq", "eq_size"),
            CmpOp::Ne => ("ne", "ne", "ne_size"),
            CmpOp::Ge => ("minInclusive", "min", "min_size"),
            CmpOp::Gt => ("minExclusive", "min", "min_size"),
        };
        Bound {
            check: format!("{function}({}, {}", self.value, lower_number(number)),
            code: match self.kind {
                QuantityKind::Value => value_code,
                QuantityKind::Size => size_code,
                QuantityKind::Field => "predicate",
            },
        }
    }
}

/// Lowers a comparison chain to a single check.
fn lower_comparison(operands: &[Expr], ops: &[CmpOp], subject: &Subject) -> Option<String> {
    let operands = operands
        .iter()
        .map(|operand| {
            match operand {
                Expr::Lit(Literal::Number(number)) => Some(lower_number(number)),
                Expr::Lit(Literal::String(string)) => Some(string_literal(string)),
                _ => subject.member(operand),
            }
        })
        .collect::<Option<Vec<_>>>()?;
    let ops = ops.iter().map(|op| format!("\"{op}\"")).collect::<Vec<_>>();
    Some(format!(
        "check(__validate.holds([{}], [{}])",
        operands.join(", "),
        ops.join(", "),
    ))
}

/// Lowers a call `matches(_, "<pattern>")`.
fn lower_matches(args: &[Expr], subject: &Subject) -> Option<String> {
    let [operand, Expr::Lit(Literal::String(pattern))] = args else {
        return None;
    };
    let value = match operand {
        Expr::Underscore => subject.value.to_owned(),
        Expr::Member { path } if path.len() == 1 => subject.field(&path[0]).0,
        _ => return None,
    };
    Some(format!("regexMatch({value}, {}", string_literal(pattern)))
}

impl Subject<'_> {
    /// Reads the value that `expr` denotes, which must be `_` or `_.<field>`.
    fn member(&self, expr: &Expr) -> Option<String> {
        match expr {
            Expr::Underscore => Some(self.read()),
            Expr::Member { path } if path.len() == 1 => Some(self.read_field(&path[0])),
            _ => None,
        }
    }

    /// Reads the value for a comparison.
    fn read(&self) -> String {
        if matches!(self.kind, ValueKind::Number) {
            numeric(&format!("{} as any", self.value))
        } else {
            format!("{} as any", self.value)
        }
    }

    /// Reads the field called `name` in the schema for a comparison.
    fn read_field(&self, name: &str) -> String {
        match self.field(name) {
            (field, true) => numeric(&field),
            (field, false) => field,
        }
    }

    /// Accesses the field called `name` in the schema. Also returns whether it is
    /// a number.
    fn field(&self, name: &str) -> (String, bool) {
        let field = match self.kind {
            ValueKind::Record(fields) => fields.get(name),
            _ => None,
        };
        let json_name = field.map_or(name, |field| &field.json_name);
        (
            format!("({} as any)[{}]", self.value, string_literal(json_name)),
            field.is_some_and(|field| field.is_number),
        )
    }
}

/// Converts a number for a comparison, because the JSON representation of 64-bit
/// integers and non-finite floats is a string.
fn numeric(value: &str) -> String {
    format!("__validate.numeric({value})")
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
