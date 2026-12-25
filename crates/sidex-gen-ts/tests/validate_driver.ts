import * as data from "./generated/data"
import type { ValidationReport } from "./validate/index"

const violations: Record<string, string[][]> = {}

function record(name: string, report: ValidationReport) {
  violations[name] = report.errors.map((error) => [error.path, error.code])
}

const user = { email: "a@example.com", age: 30, nickname: "a" } as data.User
record("user", data.User.validate(user))
record("user with an empty email", data.User.validate({ ...user, email: "" }))
record(
  "user with a large age",
  data.User.validate({ ...user, age: 200 as data.User["age"] }),
)
record(
  "user with an empty nickname",
  data.User.validate({ ...user, nickname: "" }),
)
record("custom code", data.CodeOnly.validate({ code: "lower" }))

for (const [name, wrapper, value] of [
  ["wrapper", data.Slug, "a"],
  ["wrapper with an empty value", data.Slug, ""],
  ["character outside the basic plane", data.Character, "\u{1f600}"],
  ["carriage return", data.Character, "\r"],
  ["newline", data.Character, "\n"],
  ["uppercase umlauts", data.Uppercase, "\u00c4\u00d6"],
  ["lowercase umlauts", data.Uppercase, "\u00e4\u00f6"],
  ["Arabic digits", data.Digits, "\u0663"],
  ["letters instead of digits", data.Digits, "a"],
  ["word with umlauts", data.Word, "\u00e4-b"],
  ["two words", data.Word, "a b"],
] as const) {
  const result = wrapper.tryNew(value)
  if (result.ok) {
    violations[name] = []
  } else {
    record(name, result.report)
  }
}

// Fields have validators of their own, whose paths start at the field.
record("email", data.User.fields.email.validate("a@example.com"))
record("empty email", data.User.fields.email.validate(""))
record("large age", data.User.fields.age.validate(200 as data.User["age"]))

// Integers with 64 bits may be strings. They are compared exactly, also beyond 2^53.
const limits = {
  maxSize: "9007199254740993",
  ratio: "Infinity",
  minValue: "-5",
  maxValue: "9223372036854775807",
} as unknown as data.Limits
record("limits", data.Limits.validate(limits))
record(
  "limits with a large size",
  data.Limits.validate({
    ...limits,
    maxSize: "9007199254740994",
  } as unknown as data.Limits),
)
record(
  "limits with a forbidden ratio",
  data.Limits.validate({ ...limits, ratio: 0.5 } as unknown as data.Limits),
)
record(
  "limits in the wrong order",
  data.Limits.validate({
    ...limits,
    minValue: "10",
    maxValue: "9",
  } as unknown as data.Limits),
)

const interval = { "min-value": "10", maxValue: 9 } as unknown
record(
  "interval in the wrong order",
  data.Interval.validate(interval as data.Interval),
)
record(
  "wrapped interval in the wrong order",
  data.Bounds.validate(interval as data.Bounds),
)

// Rules ignore comparisons with absent fields.
const range = { start: 1, size: 1 } as unknown as data.Range
record("range without optional fields", data.Range.validate(range))
record(
  "range in the wrong order",
  data.Range.validate({ ...range, end: 0 } as unknown as data.Range),
)
record(
  "range with a large step",
  data.Range.validate({ ...range, size: 11 } as unknown as data.Range),
)
record(
  "range with a long owner",
  data.Range.validate({
    ...range,
    owner: { "full-name": "abcdef" },
  } as unknown as data.Range),
)

// Inline fields have the path of the record that contains them.
record("inline record", data.Inlined.validate({ size: 3 } as data.Inlined))
record(
  "small inline record",
  data.Inlined.validate({ size: 2 } as data.Inlined),
)

record(
  "strings in order",
  data.Order.validate({ first: "a\uffff", last: "a\u{1f600}" }),
)
record(
  "strings with a common prefix",
  data.Order.validate({ first: "a", last: "ab" }),
)
record("equal strings", data.Order.validate({ first: "a", last: "a" }))

for (const [name, value] of [
  ["blob", "AAAA"],
  ["blob with a wrong size", "AA=="],
] as const) {
  record(name, data.Blob.validate({ data: value } as unknown as data.Blob))
}

console.log(JSON.stringify(violations))
