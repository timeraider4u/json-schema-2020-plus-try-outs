"""Every test suite below examples/ (e.g. examples/ui/v3/, examples/address/v1/).

Its schema is valid 2020-12, valid examples pass, invalid ones fail for the expected reason.

Mirrors tests/suites.ajv.test.mjs (ajv) and rust/tests/suites.rs (Rust jsonschema crate).

Run with:  python3 -m unittest -v
"""
from __future__ import annotations

import unittest

from jsonschema import Draft202012Validator

from tests.common import EXAMPLES_DIR, error_keys, expected_errors, load, load_schema, schema_path, suites


class Suites(unittest.TestCase):
    def test_there_are_suites(self):
        self.assertTrue(suites())

    def test_every_suite_has_a_schema(self):
        for suite in suites():
            with self.subTest(suite=suite):
                self.assertTrue(schema_path(suite).is_file(), f"missing {schema_path(suite)}")


class SchemasAreValid2020_12(unittest.TestCase):
    def test_schemas_declare_2020_12(self):
        for suite in suites():
            with self.subTest(suite=suite):
                self.assertEqual(load_schema(suite)["$schema"], "https://json-schema.org/draft/2020-12/schema")

    def test_schemas_pass_metaschema(self):
        for suite in suites():
            with self.subTest(suite=suite):
                Draft202012Validator.check_schema(load_schema(suite))  # raises SchemaError if broken


class ExampleFiles(unittest.TestCase):
    def test_example_dirs_are_not_empty(self):
        for suite in suites():
            for group in ("valid", "invalid"):
                with self.subTest(suite=suite, group=group):
                    self.assertTrue(list((EXAMPLES_DIR / suite / group).glob("*.json")))

    def test_valid_examples_pass(self):
        for suite in suites():
            validator = Draft202012Validator(load_schema(suite))
            for path in sorted((EXAMPLES_DIR / suite / "valid").glob("*.json")):
                with self.subTest(suite=suite, file=path.name):
                    errors = [f"{e.json_path}: {e.message}" for e in validator.iter_errors(load(path))]
                    self.assertEqual(errors, [], f"{suite}/valid/{path.name} should be valid")

    def test_every_invalid_example_has_an_expectation(self):
        for suite in suites():
            with self.subTest(suite=suite):
                on_disk = {p.name for p in (EXAMPLES_DIR / suite / "invalid").glob("*.json")}
                self.assertEqual(
                    on_disk, set(expected_errors(suite)),
                    f"keep examples/{suite}/expected-errors.json in sync with examples/{suite}/invalid/",
                )

    def test_invalid_examples_fail_for_the_expected_reason(self):
        for suite in suites():
            validator = Draft202012Validator(load_schema(suite))
            for name, expected in sorted(expected_errors(suite).items()):
                with self.subTest(suite=suite, file=name):
                    actual = error_keys(validator, load(EXAMPLES_DIR / suite / "invalid" / name))
                    self.assertTrue(actual, f"{suite}/invalid/{name} should be INVALID but validated")
                    self.assertLessEqual(expected, actual, f"{suite}/invalid/{name}: expected {expected}, got {actual}")


if __name__ == "__main__":
    unittest.main()
