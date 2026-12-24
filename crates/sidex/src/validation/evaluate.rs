//! Evaluation of expressions.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::PoisonError;
use std::sync::RwLock;

use regex::Regex;

use super::CmpOp;
use super::Expr;
use super::Operand;
use crate::View;
use crate::encode::RecordView;
use crate::formats::json::repr::widen;
use crate::types::JsonValue;

/// Evaluates an expression and returns the code of the violation, if any.
pub(crate) fn evaluate(expr: &Expr, view: &View<'_>) -> Result<Option<&'static str>, String> {
    match expr {
        Expr::Compare { operands, ops } => {
            if operands.len() != ops.len() + 1 {
                return Err("the number of operands does not match the operators".to_owned());
            }
            let Some(mut left) = resolve(&operands[0], view)? else {
                return Ok(None);
            };
            for (index, op) in ops.iter().enumerate() {
                let Some(right) = resolve(&operands[index + 1], view)? else {
                    return Ok(None);
                };
                if !compare(&left, *op, &right)? {
                    let left = (&operands[index], &left);
                    let right = (&operands[index + 1], &right);
                    return Ok(Some(code(left, *op, right)));
                }
                left = right;
            }
            Ok(None)
        }
        Expr::Matches { operand, pattern } => {
            match resolve(operand, view)? {
                None => Ok(None),
                Some(Term {
                    value: Scalar::String(text),
                    ..
                }) => Ok((!regex(pattern)?.is_match(&text)).then_some("regex")),
                Some(_) => Err("`matches` requires a string".to_owned()),
            }
        }
    }
}

/// Resolved operand.
struct Term<'v> {
    value: Scalar<'v>,
    /// Indicates whether the term is the size of a value.
    size: bool,
}

enum Scalar<'v> {
    Number(Number),
    String(Cow<'v, str>),
}

#[derive(Clone, Copy)]
enum Number {
    Int(i128),
    Float(f64),
}

impl Number {
    fn partial_cmp(self, other: Number) -> Option<Ordering> {
        match (self, other) {
            (Number::Int(left), Number::Int(right)) => Some(left.cmp(&right)),
            (left, right) => left.as_f64().partial_cmp(&right.as_f64()),
        }
    }

    fn as_f64(self) -> f64 {
        match self {
            // Precision loss is inherent to comparisons with floats.
            Number::Int(value) => value as f64,
            Number::Float(value) => value,
        }
    }
}

/// Resolves an operand, or returns `None` if it refers to an absent field.
fn resolve<'v>(operand: &Operand, view: &View<'v>) -> Result<Option<Term<'v>>, String> {
    let value = match operand {
        Operand::Value => return term(view).map(Some),
        Operand::Member(path) => return member(view, path),
        Operand::Int(value) => Scalar::Number(Number::Int(*value)),
        Operand::Float(value) => Scalar::Number(Number::Float(*value)),
        Operand::String(value) => Scalar::String(Cow::Borrowed(value)),
    };
    Ok(Some(Term { value, size: false }))
}

fn member<'v>(view: &View<'v>, path: &[&str]) -> Result<Option<Term<'v>>, String> {
    let Some((first, rest)) = path.split_first() else {
        return term(view).map(Some);
    };
    match view {
        View::Record(record) => {
            let record: &'v dyn RecordView = *record;
            let shape = record.shape();
            let index = shape
                .as_record()
                .and_then(|fields| fields.fields.iter().position(|field| field.name == *first))
                .ok_or_else(|| format!("`{shape}` has no field `{first}`"))?;
            match record.field(index) {
                Some(field) => member(&field, rest),
                None => Ok(None),
            }
        }
        _ if *first == "size" && rest.is_empty() => {
            let size = size(view)?;
            Ok(Some(Term {
                value: Scalar::Number(Number::Int(
                    i128::try_from(size).expect("every `usize` fits into `i128`"),
                )),
                size: true,
            }))
        }
        _ => Err(format!("{} has no member `{first}`", kind(view))),
    }
}

fn term<'v>(view: &View<'v>) -> Result<Term<'v>, String> {
    let int = |value: i128| Scalar::Number(Number::Int(value));
    let value = match view {
        View::I8(value) => int((*value).into()),
        View::I16(value) => int((*value).into()),
        View::I32(value) => int((*value).into()),
        View::I64(value) => int((*value).into()),
        View::U8(value) => int((*value).into()),
        View::U16(value) => int((*value).into()),
        View::U32(value) => int((*value).into()),
        View::U64(value) => int((*value).into()),
        View::Idx(value) => int(i128::try_from(*value).expect("every `usize` fits into `i128`")),
        View::F32(value) => Scalar::Number(Number::Float(widen(*value))),
        View::F64(value) => Scalar::Number(Number::Float(*value)),
        View::String(value) => Scalar::String(Cow::Borrowed(value)),
        View::Json(Cow::Borrowed(value)) => value_scalar(value)?,
        View::Json(Cow::Owned(value)) => {
            match value_scalar(value)? {
                Scalar::String(text) => Scalar::String(Cow::Owned(text.into_owned())),
                Scalar::Number(number) => Scalar::Number(number),
            }
        }
        _ => return Err(format!("{} cannot be compared", kind(view))),
    };
    Ok(Term { value, size: false })
}

fn value_scalar(value: &JsonValue) -> Result<Scalar<'_>, String> {
    match value {
        JsonValue::Number(number) => {
            Ok(Scalar::Number(match number.as_i128() {
                Some(value) => Number::Int(value),
                None => Number::Float(number.as_f64()),
            }))
        }
        JsonValue::String(value) => Ok(Scalar::String(Cow::Borrowed(value))),
        other => Err(format!("{} cannot be compared", other.kind())),
    }
}

/// Size of a string, bytes, sequence, or map.
fn size(view: &View<'_>) -> Result<usize, String> {
    match view {
        View::String(value) => Ok(value.chars().count()),
        View::Bytes(value) => Ok(value.len()),
        View::Seq(seq) => Ok(seq.len()),
        View::Map(map) => Ok(map.len()),
        View::Json(value) => {
            match value.as_ref() {
                JsonValue::String(value) => Ok(value.chars().count()),
                JsonValue::Seq(items) => Ok(items.len()),
                JsonValue::Map(entries) => Ok(entries.len()),
                other => Err(format!("{} has no size", other.kind())),
            }
        }
        _ => Err(format!("{} has no size", kind(view))),
    }
}

fn compare(left: &Term<'_>, op: CmpOp, right: &Term<'_>) -> Result<bool, String> {
    let ordering = match (&left.value, &right.value) {
        (Scalar::Number(left), Scalar::Number(right)) => left.partial_cmp(*right),
        (Scalar::String(left), Scalar::String(right)) => Some(left.cmp(right)),
        _ => return Err("a number cannot be compared with a string".to_owned()),
    };
    Ok(match ordering {
        Some(ordering) => {
            match op {
                CmpOp::Lt => ordering == Ordering::Less,
                CmpOp::Le => ordering != Ordering::Greater,
                CmpOp::Eq => ordering == Ordering::Equal,
                CmpOp::Ne => ordering != Ordering::Equal,
                CmpOp::Ge => ordering != Ordering::Less,
                CmpOp::Gt => ordering == Ordering::Greater,
            }
        }
        // `NaN` is unequal to everything and unordered.
        None => op == CmpOp::Ne,
    })
}

/// Code of a violated comparison of two operands and their terms.
fn code(left: (&Operand, &Term<'_>), op: CmpOp, right: (&Operand, &Term<'_>)) -> &'static str {
    let is_literal = |operand: &Operand| {
        matches!(
            operand,
            Operand::Int(_) | Operand::Float(_) | Operand::String(_)
        )
    };
    // Normalize to `subject op literal`.
    let ((subject, term), op) = match (is_literal(left.0), is_literal(right.0)) {
        (false, true) => (left, op),
        (true, false) => {
            let flipped = match op {
                CmpOp::Lt => CmpOp::Gt,
                CmpOp::Le => CmpOp::Ge,
                CmpOp::Ge => CmpOp::Le,
                CmpOp::Gt => CmpOp::Lt,
                other => other,
            };
            (right, flipped)
        }
        _ => return "invalid",
    };
    match (subject, term.size, op) {
        (Operand::Value, _, CmpOp::Gt | CmpOp::Ge) => "min",
        (Operand::Value, _, CmpOp::Lt | CmpOp::Le) => "max",
        (Operand::Value, _, CmpOp::Eq) => "eq",
        (Operand::Value, _, CmpOp::Ne) => "ne",
        (Operand::Member(_), true, CmpOp::Gt | CmpOp::Ge) => "min_size",
        (Operand::Member(_), true, CmpOp::Lt | CmpOp::Le) => "max_size",
        (Operand::Member(_), true, CmpOp::Eq) => "eq_size",
        (Operand::Member(_), true, CmpOp::Ne) => "ne_size",
        _ => "invalid",
    }
}

/// Returns the compiled regular expression for `pattern`.
fn regex(pattern: &'static str) -> Result<Regex, String> {
    static CACHE: OnceLock<RwLock<HashMap<&'static str, Regex>>> = OnceLock::new();
    let cache = CACHE.get_or_init(RwLock::default);
    if let Some(regex) = cache
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(pattern)
    {
        return Ok(regex.clone());
    }
    let regex = Regex::new(pattern).map_err(|error| error.to_string())?;
    cache
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(pattern, regex.clone());
    Ok(regex)
}

/// Short description of a view's kind for error messages.
fn kind(view: &View<'_>) -> &'static str {
    match view {
        View::Bool(_) => "a boolean",
        View::I8(_)
        | View::I16(_)
        | View::I32(_)
        | View::I64(_)
        | View::U8(_)
        | View::U16(_)
        | View::U32(_)
        | View::U64(_)
        | View::Idx(_) => "an integer",
        View::F32(_) | View::F64(_) => "a float",
        View::String(_) => "a string",
        View::Bytes(_) => "bytes",
        View::Uuid(_) => "a UUID",
        View::Timestamp(_) => "a timestamp",
        View::Date(_) => "a date",
        View::Seq(_) => "a sequence",
        View::Map(_) => "a map",
        View::Record(_) => "a record",
        View::Variant(_) => "a variant",
        View::Json(value) => value.kind(),
    }
}
