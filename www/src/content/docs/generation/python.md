---
title: Python
description: Parse and serialize shared models with Pydantic.
order: 3
---

The Python generator produces a typed package built on Pydantic 2. Records become models, aliases and wrappers become type aliases, and variants become unions of case models. Variant cases that encode as bare strings become string literals. It also emits a `py.typed` marker for type checkers.

## Generate a Package

Generate the [task bundle](/sidex/docs/getting-started/) into a Python package directory:

```sh
sidex generate py task_models
python -m pip install "pydantic>=2.11"
```

Generated model modules and their vendored `_sidex.py` runtime support `mypy --strict` without module exclusions.

Use Python 3.12 or newer, as used by Sidex's Python integration tests. Run your application from a directory where `task_models` is importable.

## Parse and Serialize a Record

```python
from task_models.task import Task

task = Task.model_validate_json(
    '{"title":"Write a schema","completed":false}'
)

assert task.title == "Write a schema"
assert task.description is None

encoded = task.model_dump_json(by_alias=True)
print(encoded)
```

Pydantic validates incoming values according to its model configuration. `by_alias=True` writes JSON field names. Generated models omit optional fields whose value is `None` by default. Required nullable fields and `null` inside JSON values, sequences, and maps are preserved. Passing `exclude_none=True` is unnecessary and also drops required fields whose value is `None`.

Booleans and integers require their JSON types, and integers must fit the declared range, like in the other runtimes. Only 64-bit integers also accept decimal strings. This keeps implicitly tagged variants from interpreting `1` as a boolean or `300` as a `u8`. In JSON, the keys of maps with integer keys are decimal strings.

Python's `datetime` types only cover the years 1 to 9999, so models reject other timestamps and dates.

Attributes have the field's name in `snake_case`, and JSON keys follow Sidex's naming rules, which default to camelCase. Constructors take attribute names, so models also accept them as keys when they read JSON.

An attribute ends with `_` if its name is a keyword, already taken, used by the annotations in its module, or the JSON key of another field. For example, the field `list` becomes `list_`, and its JSON key stays `list`.

## Inline Fields

An `#[json(inline)]` field holds a record, directly or through aliases and wrappers. Its nested Python model shares its JSON object with the enclosing record:

```sidex
record Payload { value: string, note?: string }
record Envelope { #[json(inline)] payload: Payload }
```

With these definitions in `messages.sidex`:

```python
from task_models.messages import Envelope

envelope = Envelope.model_validate_json('{"value":"x"}')
assert envelope.payload.value == "x"
assert envelope.model_dump_json(by_alias=True) == '{"value":"x"}'
```

Nested inline records, aliases, and wrappers of records use the same representation. Inline fields must be required, and JSON names must be unique across the flattened object. Fields within an inline record may be optional; absent values are omitted. Unknown fields are ignored by default.

## Variants and Wrappers

Use Pydantic's `TypeAdapter` for a generated variant type:

```sidex
#[json(tagged = adjacently, tag = "state", content = "value")]
variant Outcome {
    Pending,
    Complete: string,
}
```

After generating a package with this schema in `outcomes.sidex`:

```python
from pydantic import TypeAdapter
from task_models.outcomes import Outcome

adapter = TypeAdapter(Outcome)
value = adapter.validate_json('{"state":"Complete","value":"done"}')
encoded = adapter.dump_json(value, by_alias=True)
```

The adapter applies the wire representation specified by the schema. A wrapper is an alias of the wrapped type, so use `TypeAdapter` for wrappers as well.

## Access a Case Payload

Generated cases with a payload provide a `payload()` method. For an internally
tagged record case, the fields are inlined in the case model. `payload()`
constructs a fresh instance of the original record. Fields that conflict with the tag or the method end with `_` in the case model, such as `payload_`:

```sidex
record Point {
    x: i32,
    y: i32,
}

variant Position {
    Unknown,
    Known: Point,
}
```

With these definitions in `outcomes.sidex`:

```python
from pydantic import TypeAdapter
from task_models.outcomes import Position, Point

position = TypeAdapter(Position).validate_json('{"tag":"Known","x":3,"y":4}')
point = position.payload()
assert isinstance(point, Point)
assert (point.x, point.y) == (3, 4)
```

## Match Cases Without Payloads

In externally and implicitly tagged variants, cases without payloads encode as bare strings. They become string literals, while cases with payloads keep their case models:

```sidex
#[json(tagged = externally)]
variant Progress {
    Pending,
    Running,
    Done: string,
}
```

This generates `type Progress = Literal["Pending", "Running"] | Progress_Done`, and a variant whose cases all lack payloads becomes a single `Literal`. Values of cases without payloads are plain strings, and adding a case keeps the representation of the existing ones:

```python
from pydantic import TypeAdapter
from task_models.outcomes import Progress, Progress_Done

progress = TypeAdapter(Progress).validate_json('"Pending"')
assert progress == "Pending"

match progress:
    case "Pending" | "Running":
        summary = "in progress"
    case Progress_Done(value=result):
        summary = result
assert summary == "in progress"
```

## Match Fallback Cases

A [fallback case](/sidex/docs/guides/json/#unknown-cases) becomes a root model holding the entire value:

```sidex
#[json(tagged = externally)]
variant Architecture {
    Amd64,
    Arm64,
    #[json(fallback)]
    Other: string,
}
```

Readers try the other cases first:

```python
from pydantic import TypeAdapter
from task_models.outcomes import Architecture, Architecture_Other

adapter = TypeAdapter(Architecture)
assert adapter.validate_json('"Arm64"') == "Arm64"
architecture = adapter.validate_json('"Riscv64"')
assert architecture == Architecture_Other("Riscv64")
assert architecture.payload() == "Riscv64"
```

## Map Native Opaque Types

```sidex
#[json(type = "string")]
#[py(typ = "uuid.UUID")]
opaque UserId
```

The generator imports the native module and uses its type. Your Python environment must provide that module. Without a Python mapping, opaque types have the types in their `json` attribute, or hold any JSON value.

Set `opaque_lowering = "json"` to ignore native Python mappings, for example when testing raw JSON round trips:

```toml
[backend.py]
opaque_lowering = "json"
```

## Reuse Other Bundles

```toml
[backend.py.external]
identity = "identity_models"
```

Generate `identity` separately into an importable package. The generated bundle initializer resolves references between sibling schemas after loading them, including recursive references.

## Validation Rules

Pydantic performs model parsing, but Sidex's `#[validate(...)]` rules currently generate validators only for Rust and TypeScript. They are not enforced by the Python backend. Apply equivalent application checks when your Python code requires those constraints.
