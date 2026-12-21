"""Helpers shared by the Python test suites."""
from __future__ import annotations

import json
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES_DIR = ROOT / "examples"


def load(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def suites() -> list[str]:
    """Ids of all test suites: paths below examples/ of folders that contain valid/, e.g. 'ui/v3', 'address/v1'."""
    return sorted(p.parent.relative_to(EXAMPLES_DIR).as_posix() for p in EXAMPLES_DIR.glob("**/valid") if p.is_dir())


def schema_path(suite: str) -> Path:
    """'ui/v3' -> schema/ui.schema-v3.json, 'address/v1' -> schema/address.schema-v1.json."""
    domain, *variant = suite.split("/")
    return ROOT / "schema" / f"{domain}.schema{''.join('-' + v for v in variant)}.json"


def load_schema(suite: str) -> dict:
    return load(schema_path(suite))


def expected_errors(suite: str) -> dict[str, set[tuple[str, str]]]:
    """examples/SUITE/expected-errors.json as {file: {(instancePath, keyword), ...}}; shared with ajv and Rust."""
    return {
        name: {(e["instancePath"], e["keyword"]) for e in errors}
        for name, errors in load(EXAMPLES_DIR / suite / "expected-errors.json").items()
        if not name.startswith("$")
    }


def json_pointer(path) -> str:
    """jsonschema's error.path (deque of keys) -> RFC 6901 JSON Pointer, as used by ajv."""
    return "".join("/" + str(p).replace("~", "~0").replace("/", "~1") for p in path)


def error_keys(validator: Draft202012Validator, instance) -> set[tuple[str, str]]:
    return {(json_pointer(e.path), e.validator) for e in validator.iter_errors(instance)}
