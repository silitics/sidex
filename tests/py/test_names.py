"""Names with a meaning in Python do not break the generated code."""

import json
from pathlib import Path

import pydantic
import pytest


@pytest.fixture(scope="module")
def names(generate):
    """Generate models with the names of keywords, builtins, and types."""
    return generate(Path(__file__).resolve().parent / "names", "names_models").names


def round_trip(typ, value):
    """Read a value and return its serialization."""
    adapter = pydantic.TypeAdapter(typ)
    parsed = adapter.validate_json(json.dumps(value))
    return json.loads(adapter.dump_json(parsed, by_alias=True))


def test_records(names):
    """Fields keep their JSON names, whatever the attributes are called."""
    value = {
        "list": ["a"],
        "dict": {"a": "b"},
        "modelConfig": True,
        "Hidden": 1,
        "userName": "x",
        "userName2": "y",
        "none": {"class": "z"},
    }
    assert round_trip(names.Literal, value) == value
    assert names.Literal.model_validate(value).user_name_ == "y"
    value = {"point": {"point": {}}}
    assert round_trip(names.point, value) == value


def test_variants(names):
    """Tags and payload fields have distinct attributes."""
    value = {"@type": "Created", "type": "a", "payload": "b"}
    assert round_trip(names.Event, value) == value
    event = pydantic.TypeAdapter(names.Event).validate_python(value)
    assert event.payload() == names.Created(type="a", payload="b")
    value = {"@type": "Renamed", "content": "a"}
    assert round_trip(names.Event, value) == value


def test_tag_with_record_fallback(names):
    """The tag keeps its name if the fallback case has a field for it."""
    adapter = pydantic.TypeAdapter(names.Status)
    assert adapter.validate_python({"state": "Running"}).state == "Running"
    assert adapter.validate_python({"state": "Paused"}).payload().state == "Paused"


def test_opaque_types(names):
    """Opaque types without a declared type hold any JSON value."""
    assert round_trip(names.Anything, {"a": [None]}) == {"a": [None]}
    assert round_trip(names.Flag, True) is True
    with pytest.raises(pydantic.ValidationError):
        pydantic.TypeAdapter(names.Flag).validate_python(1)


def test_empty_variants(names):
    """Variants without cases have no values."""
    with pytest.raises(pydantic.ValidationError):
        pydantic.TypeAdapter(names.Never).validate_python({})
