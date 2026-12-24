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

for (const [name, value] of [
  ["wrapper", "a"],
  ["wrapper with an empty value", ""],
] as const) {
  const slug = data.Slug.tryNew(value)
  if (slug.ok) {
    violations[name] = []
  } else {
    record(name, slug.report)
  }
}

// Fields have validators of their own, whose paths start at the field.
record("email", data.User.fields.email.validate("a@example.com"))
record("empty email", data.User.fields.email.validate(""))
record(
  "large age",
  data.User.fields.age.validate(200 as data.User["age"]),
)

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

console.log(JSON.stringify(violations))
