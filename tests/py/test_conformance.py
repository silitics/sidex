"""Check that generated Python treats documents like the other languages."""

import json
import tomllib
from pathlib import Path

import pydantic
import pytest

BUNDLE = Path(__file__).resolve().parents[1] / "json"
CASES = tomllib.loads((BUNDLE / "conformance.toml").read_text("utf-8"))

ACCEPTED = [
    (typ, document, canonical)
    for typ, cases in CASES.items()
    for document, canonical in [
        *((document, document) for document in cases.get("canonical", [])),
        *cases.get("accepted", []),
    ]
]
REJECTED = [
    (typ, document)
    for typ, cases in CASES.items()
    for document in cases.get("rejected", [])
]


@pytest.fixture(scope="module")
def adapter(generate):
    """Create the adapter for a type of the schema `conformance`."""
    module = generate(BUNDLE, "conformance_models").conformance
    return lambda typ: pydantic.TypeAdapter(getattr(module, typ))


@pytest.mark.parametrize("typ,document,canonical", ACCEPTED)
def test_accepted_documents(adapter, typ, document, canonical):
    """Read documents and write them in their canonical form."""
    value = adapter(typ).validate_json(document)
    assert json.loads(adapter(typ).dump_json(value, by_alias=True)) == json.loads(canonical)


@pytest.mark.parametrize("typ,document", REJECTED)
def test_rejected_documents(adapter, typ, document):
    """Reject documents that other languages reject."""
    with pytest.raises(pydantic.ValidationError):
        adapter(typ).validate_json(document)
