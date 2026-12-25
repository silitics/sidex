//! Checking the rules of a value and its nested values.

use std::borrow::Cow;

use super::Rule;
use super::ValidationError;
use super::ValidationReport;
use super::evaluate::evaluate;
use crate::Encode;
use crate::Shape;
use crate::Shaped;
use crate::View;
use crate::decode::PathSegment;
use crate::encode::RecordView;
use crate::encode::VariantView;
use crate::formats::json;
use crate::formats::json::Tagging;
use crate::shape::RecordShape;
use crate::shape::ShapeKind;
use crate::types::Str;

/// Checks the rules of `value` and of the values nested in it.
pub fn validate<T: Shaped + Encode + ?Sized>(value: &T) -> Result<(), ValidationReport> {
    let mut walker = Walker::default();
    walker.check(&value.encode(), T::SHAPE);
    if walker.errors.is_empty() {
        Ok(())
    } else {
        Err(ValidationReport {
            errors: walker.errors,
        })
    }
}

/// Walks a value and its shape, collecting violations.
#[derive(Default)]
struct Walker {
    path: Vec<PathSegment>,
    errors: Vec<ValidationError>,
}

impl Walker {
    fn check(&mut self, view: &View<'_>, shape: &'static Shape) {
        self.apply(shape.rules, view);
        match (&shape.kind, view) {
            (ShapeKind::Wrapper(inner), _) => self.check(view, inner()),
            (ShapeKind::Record(record), View::Record(fields)) => self.record(*fields, record),
            (ShapeKind::Variant(_), View::Variant(variant)) => self.variant(*variant),
            (ShapeKind::Sequence(item), View::Seq(seq)) => {
                let mut index = 0;
                let result = seq.each(&mut |element| {
                    self.within(PathSegment::Index(index), |walker| {
                        walker.check(&element, item());
                    });
                    index += 1;
                    Ok(())
                });
                if let Err(error) = result {
                    self.report("invalid", Cow::Owned(error.to_string()));
                }
            }
            (ShapeKind::Map(key_shape, value), View::Map(map)) => {
                let result = map.each(&mut |key, entry| {
                    json::with_map_key(&key, &mut |name| {
                        self.within(PathSegment::Key(name.into()), |walker| {
                            walker.check(&key, key_shape());
                            walker.check(&entry, value());
                        });
                        Ok(())
                    })
                });
                if let Err(error) = result {
                    self.report("invalid", Cow::Owned(error.to_string()));
                }
            }
            _ => {}
        }
    }

    fn record(&mut self, fields: &dyn RecordView, record: &'static RecordShape) {
        for (index, field) in record.fields.iter().enumerate() {
            let Some(value) = fields.field(index) else {
                continue;
            };
            let check = |walker: &mut Walker| {
                walker.apply(field.rules, &value);
                walker.check(&value, (field.shape)());
            };
            if field.json.inline {
                check(self);
            } else {
                self.within(PathSegment::Key(Str::from_static(field.json.name)), check);
            }
        }
    }

    fn variant(&mut self, variant: &dyn VariantView) {
        let shape = variant.shape();
        let Some(variant_shape) = shape.as_variant() else {
            return;
        };
        let Some(case) = variant_shape.cases.get(variant.case()) else {
            return;
        };
        let (Some(payload), Some(payload_shape)) = (variant.payload(), case.payload) else {
            return;
        };
        let payload_shape = payload_shape();
        // The segment follows the JSON representation of the variant.
        let segment = match variant_shape.json {
            _ if case.json.fallback => None,
            Tagging::External => Some(case.json.name),
            Tagging::Implicit => None,
            Tagging::Internal { .. } | Tagging::Adjacent { .. } => {
                case.json.content_field(variant_shape.json, payload_shape)
            }
        };
        match segment {
            Some(name) => {
                self.within(PathSegment::Key(Str::from_static(name)), |walker| {
                    walker.check(&payload, payload_shape);
                })
            }
            None => self.check(&payload, payload_shape),
        }
    }

    fn apply(&mut self, rules: &'static [Rule], view: &View<'_>) {
        for rule in rules {
            match evaluate(&rule.expr, view) {
                Ok(None) => {}
                Ok(Some(code)) => {
                    let code = rule.code.unwrap_or(code);
                    let message = rule.message.unwrap_or_else(|| default_message(code));
                    self.report(code, Cow::Borrowed(message));
                }
                Err(reason) => {
                    let message = format!("rule `{}` cannot be evaluated: {reason}", rule.source);
                    self.report("invalid_rule", Cow::Owned(message));
                }
            }
        }
    }

    fn within(&mut self, segment: PathSegment, f: impl FnOnce(&mut Walker)) {
        self.path.push(segment);
        f(self);
        self.path.pop();
    }

    fn report(&mut self, code: &'static str, message: Cow<'static, str>) {
        self.errors.push(ValidationError {
            path: self.path.iter().cloned().collect(),
            code,
            message,
        });
    }
}

/// Returns the message of violations with the given code.
fn default_message(code: &str) -> &'static str {
    match code {
        "min" => "Value is below the minimum.",
        "max" => "Value is above the maximum.",
        "eq" => "Value does not match the expected value.",
        "ne" => "Value matches a forbidden value.",
        "min_size" => "Value is below the minimum size.",
        "max_size" => "Value exceeds the maximum size.",
        "eq_size" => "Value does not have the expected size.",
        "ne_size" => "Value has a forbidden size.",
        "regex" => "Value does not match the required pattern.",
        _ => "Value is not valid.",
    }
}
