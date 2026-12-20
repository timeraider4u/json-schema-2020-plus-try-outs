# json-schema-2020-plus-try-outs
JSON Schema 2020+ Try-outs

## Component "inheritance" with JSON Schema 2020-12

`schema/ui.schema.json` describes a **container** whose `children` array holds **components**:

| "Class"       | Inherits from | Own rules                                                   |
|---------------|---------------|-------------------------------------------------------------|
| `component`   | –             | required `type` (`button`/`label`/`textbox`), `name`, `visible` |
| `label`       | `component`   | `type` = `"label"`, required `text` (string)                |
| `button`      | `component`   | `type` = `"button"`, required `caption`, optional `enabled` |
| `textbox`     | `component`   | `type` = `"textbox"`, optional `value`, `maxLength` (≥ 1)   |

So a label without `text` is **invalid**.

### How it works

JSON Schema has no inheritance, only *composition*. Two 2019-09+ features make that composition behave like inheritance:

1. **`$ref` with sibling keywords.** A sub-component `$ref`s the base and adds its own `properties`/`required` (like `extends`). Before 2019-09, keywords next to `$ref` were ignored.
2. **`unevaluatedProperties: false`.** This closes the sub-component. Unlike `additionalProperties`, it *sees properties evaluated by the referenced base*, so `name`/`visible` are allowed while unknown fields (e.g. `caption` on a label) are rejected.
   The test `WhyUnevaluatedPropertiesIsNeeded` shows that `additionalProperties: false` would reject a perfectly valid label.

The base `component` stays **open** (no `unevaluatedProperties`), otherwise no subtype could add fields.

**Dispatch (polymorphism):** `anyComponent` first checks the base, then uses `if`/`then` on the discriminator `type` to apply exactly one sub-schema. `oneOf` would also work. However, when nothing matches it reports "not valid under any of the given schemas", while `if`/`then` points at the precise problem (`'text' is a required property`).

### Run it

Needs Python ≥ 3.9 and `jsonschema` ≥ 4.10 (`pip install -r requirements.txt`).

```sh
python3 -m unittest -v             # automated tests
python3 validate.py --demo         # validate every file in examples/ and print errors
python3 validate.py my-ui.json     # validate your own file (exit code 1 if invalid)
```

The tests check that:
- the schema itself is a valid 2020-12 schema (metaschema check),
- every file in `examples/valid/` passes,
- every file in `examples/invalid/` fails **for the expected reason** (JSON path + keyword, see `EXPECTED_ERRORS`),
- inheritance rules hold (base fields inherited and mandatory, no fields leaking between sibling types),
- removing `unevaluatedProperties` or replacing it with `additionalProperties` breaks things (negative controls).

To add a case, drop a JSON file into `examples/valid/` or `examples/invalid/`. Invalid files also need an entry in `EXPECTED_ERRORS` in `tests/test_ui_schema.py`; a test enforces this.

GitHub Actions (`.github/workflows/validate.yml`) runs all of this on every push and pull request.

### Notes / limits

- Any compliant 2020-12 validator works, e.g. [ajv](https://ajv.js.org/) with `ajv/dist/2020` for JavaScript.
- Adding a new component type means touching the schema in three places: its `$def`, the `type` enum in the base, and a dispatch branch in `anyComponent`.
