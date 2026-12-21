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

### Stack Overflow: `allOf` with `additionalProperties`

[Stack Overflow 22689900](https://stackoverflow.com/questions/22689900/json-schema-allof-with-additionalproperties) asks the same thing in its smallest form: `shipping_address` extends the `address` definition with a required `type` via `allOf`, and adding `additionalProperties: false` next to `allOf` then rejects **every** address, because `additionalProperties` only sees the `properties` next to it, not those inside `allOf`.

`stackoverflow/22689900-allof-additionalproperties.json` holds the question's and the answers' schemas (translated to 2020-12, `definitions` → `$defs`) as a data-driven suite in the format of the official [JSON-Schema-Test-Suite](https://github.com/json-schema-org/JSON-Schema-Test-Suite): groups of schema + cases, plus the errors each invalid case must report. It covers:

| Schema variant | Result |
|---|---|
| The question's schema | valid, but unknown properties in `shipping_address` slip through |
| The asker's attempt: `additionalProperties: false` next to `allOf` | even the question's valid instance is rejected |
| `additionalProperties: false` inside the `address` definition | the extension can no longer add `type` |
| Answers [23001194](https://stackoverflow.com/a/23001194) / [72727053](https://stackoverflow.com/a/72727053): `unevaluatedProperties: false` next to `allOf` (2019-09+) | works: properties evaluated inside `allOf` count |
| Answers [22693428](https://stackoverflow.com/a/22693428) / [38719753](https://stackoverflow.com/a/38719753): move `type` up, repeat inherited names as `{}` stubs | works in draft-04, but every name is listed twice |
| Answer [24365393](https://stackoverflow.com/a/24365393): close `billing_address` and `shipping_address` separately, each with stubs and its own `required` | works; the answer's missing commas are fixed |

All three tools run it: `tests/test_so_allof_additional_properties.py`, `tests/so-allof-additional-properties.ajv.test.mjs` (with `strictTypes` off, since the question's `allOf` branch has no `"type": "object"`), and `rust/tests/so_allof_additional_properties.rs`. The usual `python3 -m unittest -v` / `npm test` / `cargo test` commands include it.

### Notes / limits

- ajv's strict mode (`strictTypes`) demands an explicit `"type": "object"` wherever `required`/`properties` are used, even if the type already comes in via `$ref` or the schema is an `if` condition. The schema therefore states it explicitly; this does not change what is valid.
- The validators report slightly different *extra* errors (ajv adds a summary `if` error; Python jsonschema and the Rust crate additionally report properties of a failed base as unevaluated). The expectations only list the root-cause errors, which all of them report identically.
- Adding a new component type means touching the schema in three places: its `$def`, the `type` enum in the base, and a dispatch branch in `anyComponent`.
