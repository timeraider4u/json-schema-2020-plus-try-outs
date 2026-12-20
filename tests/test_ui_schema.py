"""Automated proof that schema/ui.schema.json models component 'inheritance' correctly.

Run with:  python3 -m unittest -v
"""
from __future__ import annotations

import copy
import json
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
SCHEMA = json.loads((ROOT / "schema" / "ui.schema.json").read_text(encoding="utf-8"))
VALID_DIR = ROOT / "examples" / "valid"
INVALID_DIR = ROOT / "examples" / "invalid"

# For every invalid example: the (JSON path, failing keyword) that MUST be reported.
# This ensures each file fails for the intended reason, not for some accidental one.
EXPECTED_ERRORS: dict[str, set[tuple[str, str]]] = {
    "label-missing-text.json":         {("$.children[0]", "required")},
    "label-text-wrong-type.json":      {("$.children[0].text", "type")},
    "label-with-button-property.json": {("$.children[0]", "unevaluatedProperties")},
    "button-missing-caption.json":     {("$.children[0]", "required")},
    "component-missing-name.json":     {("$.children[0]", "required")},
    "component-missing-visible.json":  {("$.children[0]", "required")},
    "component-missing-type.json":     {("$.children[0]", "required")},
    "component-unknown-type.json":     {("$.children[0].type", "enum")},
    "visible-not-boolean.json":        {("$.children[0].visible", "type")},
    "textbox-maxlength-zero.json":     {("$.children[0].maxLength", "minimum")},
    "invalid-in-second-child.json":    {("$.children[1]", "required")},
    "children-not-array.json":         {("$.children", "type")},
    "container-unknown-property.json": {("$", "additionalProperties")},
}


def load(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def error_keys(validator: Draft202012Validator, instance) -> set[tuple[str, str]]:
    return {(e.json_path, e.validator) for e in validator.iter_errors(instance)}


class SchemaIsValid2020_12(unittest.TestCase):
    def test_schema_declares_2020_12(self):
        self.assertEqual(SCHEMA["$schema"], "https://json-schema.org/draft/2020-12/schema")

    def test_schema_passes_metaschema(self):
        Draft202012Validator.check_schema(SCHEMA)  # raises SchemaError if broken


class ExampleFiles(unittest.TestCase):
    validator = Draft202012Validator(SCHEMA)

    def test_example_dirs_are_not_empty(self):
        self.assertTrue(list(VALID_DIR.glob("*.json")))
        self.assertTrue(list(INVALID_DIR.glob("*.json")))

    def test_valid_examples_pass(self):
        for path in sorted(VALID_DIR.glob("*.json")):
            with self.subTest(file=path.name):
                errors = [f"{e.json_path}: {e.message}" for e in self.validator.iter_errors(load(path))]
                self.assertEqual(errors, [], f"{path.name} should be valid")

    def test_every_invalid_example_has_an_expectation(self):
        on_disk = {p.name for p in INVALID_DIR.glob("*.json")}
        self.assertEqual(on_disk, set(EXPECTED_ERRORS), "keep EXPECTED_ERRORS in sync with examples/invalid/")

    def test_invalid_examples_fail_for_the_expected_reason(self):
        for name, expected in sorted(EXPECTED_ERRORS.items()):
            with self.subTest(file=name):
                actual = error_keys(self.validator, load(INVALID_DIR / name))
                self.assertTrue(actual, f"{name} should be INVALID but validated")
                self.assertLessEqual(expected, actual, f"{name}: expected {expected}, got {actual}")

    def test_label_missing_text_reports_text(self):
        """The headline case from the question, checked down to the message."""
        errors = list(self.validator.iter_errors(load(INVALID_DIR / "label-missing-text.json")))
        self.assertTrue(any(e.validator == "required" and "'text'" in e.message for e in errors))


class InheritanceSemantics(unittest.TestCase):
    """Inline cases that pin down the 'class hierarchy' rules."""

    validator = Draft202012Validator(SCHEMA)

    def child(self, **component):
        return {"children": [component]}

    def assertValid(self, instance):
        errors = [f"{e.json_path}: {e.message}" for e in self.validator.iter_errors(instance)]
        self.assertEqual(errors, [])

    def assertInvalid(self, instance):
        self.assertFalse(self.validator.is_valid(instance))

    def test_label_inherits_base_fields(self):
        # name/visible are not declared in 'label' itself, only in the base, yet are accepted...
        self.assertValid(self.child(type="label", name="l", visible=True, text="t"))
        # ...and remain mandatory.
        self.assertInvalid(self.child(type="label", visible=True, text="t"))
        self.assertInvalid(self.child(type="label", name="l", text="t"))

    def test_subtype_fields_do_not_leak_across_siblings(self):
        # 'text' belongs to label, 'caption' to button: no cross-over allowed.
        self.assertInvalid(self.child(type="button", name="b", visible=True, caption="c", text="t"))
        self.assertInvalid(self.child(type="label", name="l", visible=True, text="t", caption="c"))

    def test_base_cannot_be_instantiated_without_concrete_rules(self):
        # A 'label' that only satisfies the base is rejected (it is not a complete label).
        self.assertInvalid(self.child(type="label", name="l", visible=True))

    def test_textbox_has_no_extra_mandatory_fields(self):
        self.assertValid(self.child(type="textbox", name="t", visible=True))

    def test_empty_name_rejected(self):
        self.assertInvalid(self.child(type="textbox", name="", visible=True))


class WhyUnevaluatedPropertiesIsNeeded(unittest.TestCase):
    """Negative controls: show that the 2019-09+/2020-12 keyword is what makes this work."""

    sample_label = {"children": [{"type": "label", "name": "l", "visible": True, "text": "t"}]}
    label_with_foreign_field = {
        "children": [{"type": "label", "name": "l", "visible": True, "text": "t", "caption": "x"}]
    }

    def test_without_unevaluated_properties_subtypes_are_not_closed(self):
        schema = copy.deepcopy(SCHEMA)
        del schema["$defs"]["label"]["unevaluatedProperties"]
        self.assertTrue(Draft202012Validator(schema).is_valid(self.label_with_foreign_field),
                        "without the keyword, unknown fields slip through")

    def test_additional_properties_breaks_inheritance(self):
        # The draft-07 way: additionalProperties only sees the *local* 'properties',
        # so the inherited name/visible are rejected even on a perfectly good label.
        schema = copy.deepcopy(SCHEMA)
        label = schema["$defs"]["label"]
        del label["unevaluatedProperties"]
        label["additionalProperties"] = False
        errors = list(Draft202012Validator(schema).iter_errors(self.sample_label))
        self.assertTrue(any(e.validator == "additionalProperties" for e in errors))


if __name__ == "__main__":
    unittest.main()
