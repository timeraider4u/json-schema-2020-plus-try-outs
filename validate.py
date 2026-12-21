#!/usr/bin/env python3
"""Validate JSON files against the schemas in schema/ (JSON Schema 2020-12).

Test suites are grouped by domain below examples/. A suite is a folder with valid/ and invalid/ examples
(plus invalid/'s expected-errors.json); its schema is found by its path:
    examples/ui/v3/       ->  schema/ui.schema-v3.json
    examples/address/v1/  ->  schema/address.schema-v1.json

Usage:
    python3 validate.py                                  # validate the examples of every suite
    python3 validate.py --schema SUITE FILE [FILE ...]   # e.g. --schema ui/v3, --schema address/v6

Exit code: 0 if every file is valid, 1 otherwise, 2 on usage errors.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent
SCHEMA_DIR = ROOT / "schema"
EXAMPLES_DIR = ROOT / "examples"


def suites() -> list[str]:
    """Ids of all test suites: paths below examples/ of folders that contain valid/, e.g. 'ui/v3', 'address/v1'."""
    return sorted(p.parent.relative_to(EXAMPLES_DIR).as_posix() for p in EXAMPLES_DIR.glob("**/valid") if p.is_dir())


def schema_path(suite: str) -> Path:
    """'ui/v3' -> schema/ui.schema-v3.json, 'address/v1' -> schema/address.schema-v1.json."""
    domain, *variant = suite.split("/")
    return SCHEMA_DIR / f"{domain}.schema{''.join('-' + v for v in variant)}.json"


def load_validator(suite: str) -> Draft202012Validator:
    schema = json.loads(schema_path(suite).read_text(encoding="utf-8"))
    # Fail loudly if the schema itself is not a valid 2020-12 schema.
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema)


def errors_for(validator: Draft202012Validator, instance) -> list:
    """All validation errors, de-duplicated and sorted by location.

    Duplicates occur when a base schema is reached twice (in the ui schema: directly from
    'anyComponent' and again through the sub-component's $ref).
    """
    unique = {(e.json_path, e.validator, e.message): e for e in validator.iter_errors(instance)}
    return [unique[k] for k in sorted(unique)]


def validate_file(validator: Draft202012Validator, path: Path) -> bool:
    instance = json.loads(path.read_text(encoding="utf-8"))
    errors = errors_for(validator, instance)
    rel = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
    if not errors:
        print(f"  VALID    {rel}")
        return True
    print(f"  INVALID  {rel}")
    for err in errors:
        print(f"             - {err.json_path}: [{err.validator}] {err.message}")
    return False


def validate_all() -> int:
    all_ok = True
    for suite in suites():
        validator = load_validator(suite)
        print(f"\n[{suite}] {schema_path(suite).relative_to(ROOT)}")
        for group in ("valid", "invalid"):
            print(f"examples/{suite}/{group}/")
            for path in sorted((EXAMPLES_DIR / suite / group).glob("*.json")):
                all_ok &= validate_file(validator, path)
    return 0 if all_ok else 1


def main(argv: list[str]) -> int:
    if not argv:
        return validate_all()
    if argv[0] != "--schema" or len(argv) < 3:
        print(__doc__)
        return 2
    suite, files = argv[1], argv[2:]
    if not schema_path(suite).is_file():
        print(f"unknown suite '{suite}': no {schema_path(suite).relative_to(ROOT)} (known: {', '.join(suites())})")
        return 2
    validator = load_validator(suite)
    results = [validate_file(validator, Path(p).resolve()) for p in files]
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
