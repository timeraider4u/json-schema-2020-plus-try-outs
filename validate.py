#!/usr/bin/env python3
"""Validate JSON files against schema/ui.schema.json (JSON Schema 2020-12).

Usage:
    python3 validate.py FILE [FILE ...]
    python3 validate.py --demo      # validate everything below examples/

Exit code: 0 if every file is valid, 1 otherwise.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent
SCHEMA_PATH = ROOT / "schema" / "ui.schema.json"


def load_validator() -> Draft202012Validator:
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    # Fail loudly if the schema itself is not a valid 2020-12 schema.
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema)


def errors_for(validator: Draft202012Validator, instance) -> list:
    """All validation errors, de-duplicated and sorted by location.

    Duplicates occur because the base 'component' schema is reached twice
    (directly from 'anyComponent' and again through the sub-component's $ref).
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


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 2
    validator = load_validator()
    if argv == ["--demo"]:
        all_ok = True
        for group in ("valid", "invalid"):
            print(f"\nexamples/{group}/")
            for path in sorted((ROOT / "examples" / group).glob("*.json")):
                all_ok &= validate_file(validator, path)
        return 0 if all_ok else 1
    results = [validate_file(validator, Path(p).resolve()) for p in argv]
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
