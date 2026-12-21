"""Stack Overflow 22689900 'JSON schema: allOf with additionalProperties', checked with Python jsonschema.

Runs the shared, data-driven suite in stackoverflow/22689900-allof-additionalproperties.json
(also run by tests/so-allof-additional-properties.ajv.test.mjs and rust/tests/so_allof_additional_properties.rs).

Run with:  python3 -m unittest -v
"""
from __future__ import annotations

import json
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

from tests.test_ui_schema import error_keys

ROOT = Path(__file__).resolve().parent.parent
SUITE = json.loads(
    (ROOT / "stackoverflow" / "22689900-allof-additionalproperties.json").read_text(encoding="utf-8")
)


class AllOfWithAdditionalProperties(unittest.TestCase):
    def test_suite_is_not_empty(self):
        self.assertTrue(SUITE["groups"])
        self.assertTrue(all(group["tests"] for group in SUITE["groups"]))

    def test_schemas_are_valid_2020_12(self):
        for group in SUITE["groups"]:
            with self.subTest(group=group["description"]):
                self.assertEqual(group["schema"]["$schema"], "https://json-schema.org/draft/2020-12/schema")
                Draft202012Validator.check_schema(group["schema"])

    def test_cases(self):
        for group in SUITE["groups"]:
            validator = Draft202012Validator(group["schema"])
            for case in group["tests"]:
                with self.subTest(group=group["description"], case=case["description"]):
                    actual = error_keys(validator, case["data"])
                    if case["valid"]:
                        self.assertEqual(actual, set(), "should be valid")
                    else:
                        self.assertTrue(actual, "should be INVALID but validated")
                        expected = {(e["instancePath"], e["keyword"]) for e in case.get("errors", [])}
                        self.assertLessEqual(expected, actual)


if __name__ == "__main__":
    unittest.main()
