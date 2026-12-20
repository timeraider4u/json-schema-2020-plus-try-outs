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

The same schema, examples and expected errors are checked by **three independent 2020-12 validators**:

| | Python ([jsonschema](https://python-jsonschema.readthedocs.io/)) | Node.js ([ajv](https://ajv.js.org/), strict mode) | Rust ([jsonschema crate](https://crates.io/crates/jsonschema)) |
|---|---|---|---|
| Requirements | Python ≥ 3.9, `pip install -r requirements.txt` | Node.js ≥ 20, `npm ci` | Rust ≥ 1.85 (edition 2024), run from `rust/` |
| Automated tests | `python3 -m unittest -v` | `npm test` | `cargo test` |
| Validate all examples | `python3 validate.py --demo` | `npm run demo` | `cargo run -- --demo` |
| Validate your own file | `python3 validate.py my-ui.json` | `node validate.mjs my-ui.json` | `cargo run -- my-ui.json` |

The command-line validators exit with code 1 if any file is invalid.

All three test suites (`tests/test_ui_schema.py`, `tests/ui-schema.ajv.test.mjs`, `rust/tests/ui_schema.rs`) check that:
- the schema itself is a valid 2020-12 schema (metaschema check; ajv also compiles it in strict mode, Rust compiles it with the 2020-12 dialect),
- every file in `examples/valid/` passes,
- every file in `examples/invalid/` fails **for the expected reason**: JSON Pointer + keyword, as listed in `examples/expected-errors.json`, which all suites share,
- inheritance rules hold (base fields inherited and mandatory, no fields leaking between sibling types),
- removing `unevaluatedProperties` or replacing it with `additionalProperties` breaks things (negative controls).

To add a case, drop a JSON file into `examples/valid/` or `examples/invalid/`. Invalid files also need an entry in `examples/expected-errors.json`; a test enforces this.

GitHub Actions (`.github/workflows/validate.yml`) runs all three suites, as separate jobs, on every push and pull request.

### Notes / limits

- ajv's strict mode (`strictTypes`) demands an explicit `"type": "object"` wherever `required`/`properties` are used, even if the type already comes in via `$ref` or the schema is an `if` condition. The schema therefore states it explicitly; this does not change what is valid.
- The validators report slightly different *extra* errors (ajv adds a summary `if` error; Python jsonschema and the Rust crate additionally report properties of a failed base as unevaluated). The expectations only list the root-cause errors, which all of them report identically.
- Adding a new component type means touching the schema in three places: its `$def`, the `type` enum in the base, and a dispatch branch in `anyComponent`.
