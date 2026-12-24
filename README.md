# json-schema-2020-plus-try-outs
Test suites for JSON Schema 2020-12 patterns (inheritance via `unevaluatedProperties`, `allOf`/`additionalProperties`), checked by ajv, python-jsonschema and Rust jsonschema.

Each try-out is a **test suite**: a schema plus valid and invalid example files. Suites are grouped by domain below `examples/`, and each suite's path names its schema:

| Suite | Schema | Examples |
|---|---|---|
| **`ui/suggested`** | **`schema/ui.schema-suggested.json`** | `examples/ui/suggested/` |
| `ui/v1` … `ui/v3` | `schema/ui.schema-v1.json` … `-v3.json` | `examples/ui/v1/` … `v3/` |
| **`address/suggested`** | **`schema/address.schema-suggested.json`** | `examples/address/suggested/` |
| `address/v1` … `address/v6` | `schema/address.schema-v1.json` … `-v6.json` | `examples/address/v1/` … `v6/` |

**Looking for the schema to use?** Take the `suggested` one of each domain: it is the recommended JSON Schema 2020-12 solution, and its `valid/` and `invalid/` examples show what it accepts and rejects. The numbered variants document the road there (the questions' schemas, failed attempts and older answers).

A suite folder holds `valid/` (files that must pass), `invalid/` (files that must fail) and `expected-errors.json` (why each invalid file must fail: JSON Pointer + keyword).

## Run it

Every suite (schema, examples and expected errors) is checked by **three independent 2020-12 validators**:

| | Python ([jsonschema](https://python-jsonschema.readthedocs.io/)) | Node.js ([ajv](https://ajv.js.org/), strict mode) | Rust ([jsonschema crate](https://crates.io/crates/jsonschema)) |
|---|---|---|---|
| Requirements | Python ≥ 3.9, `pip install -r requirements.txt` | Node.js ≥ 20, `npm ci` | Rust ≥ 1.85 (edition 2024), run from `rust/` |
| Automated tests (all suites) | `python3 -m unittest -v` | `npm test` | `cargo test` |
| Validate the examples of all suites | `python3 validate.py` | `npm run validate` | `cargo run` |
| Validate your own file | `python3 validate.py --schema ui/suggested my-ui.json` | `node validate.mjs --schema ui/suggested my-ui.json` | `cargo run -- --schema ui/suggested my-ui.json` |

`--schema` takes a suite id such as `ui/suggested` or `address/v6`. The command-line validators exit with code 1 if any file is invalid. Without arguments that is expected, since every suite has invalid examples.

There is no suite-specific test code. For **every suite**, the generic tests (`tests/test_suites.py`, `tests/suites.ajv.test.mjs`, `rust/tests/suites.rs`) check that:
- the schema is a valid 2020-12 schema (metaschema check; ajv also compiles it in strict mode, Rust compiles it with the 2020-12 dialect),
- every file in `valid/` passes,
- every file in `invalid/` fails **for the expected reason**: JSON Pointer + keyword, as listed in the suite's `expected-errors.json`, which all three tools share.

To add a case, drop a JSON file into a suite's `valid/` or `invalid/`. Invalid files also need an entry in that suite's `expected-errors.json`; a test enforces this. To add a suite, create `examples/<domain>/` (or `examples/<domain>/<variant>/`) with `valid/`, `invalid/` and `expected-errors.json`, plus `schema/<domain>.schema.json` (or `schema/<domain>.schema-<variant>.json`); all three tools pick it up automatically.

The shared test helpers are in `tests/common.py`, `tests/ajv-common.mjs` and `rust/src/lib.rs` (crate `schema-check`).

GitHub Actions (`.github/workflows/validate.yml`) runs all three tools, as separate jobs, on every push and pull request.

## `ui`: component "inheritance" with JSON Schema 2020-12

`schema/ui.schema-suggested.json` (recommended) describes a **container** whose `children` array holds **components**:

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
   The suite `ui/v2` shows that `additionalProperties: false` would reject a perfectly valid label.

The base `component` stays **open** (no `unevaluatedProperties`), otherwise no subtype could add fields.

**Dispatch (polymorphism):** `anyComponent` first checks the base, then uses `if`/`then` on the discriminator `type` to apply exactly one sub-schema. `oneOf` would also work. However, when nothing matches it reports "not valid under any of the given schemas", while `if`/`then` points at the precise problem (`'text' is a required property`).

Two variants act as negative controls, showing that `unevaluatedProperties` is what makes this work. They differ from v3 only in how the three sub-components are closed, and all three suites share the same instance files:

| Suite | Sub-components closed with | Result |
|---|---|---|
| `ui/v1` | nothing | fields of a sibling type slip through (`caption` on a label, `text` on a button) |
| `ui/v2` | `additionalProperties: false` (the draft-07 way) | it only sees the sub-component's own `properties`, so the inherited `name`/`visible` are rejected: every component is invalid, only the empty container passes |
| `ui/v3` | `unevaluatedProperties: false` | inherited fields allowed, unknown fields rejected |
| **`ui/suggested`** | `unevaluatedProperties: false` | **recommended**: validates exactly like v3 (same examples, same expected errors), and every definition is documented with `title`/`description` |

The inheritance rules are pinned down by example files: base fields are inherited and mandatory (`label-missing-name`, `label-missing-visible`), sub-component fields do not leak between siblings (`label-with-button-property`, `button-with-label-property`), and a label that only satisfies the base is rejected (`label-missing-text`).

## `address`: Stack Overflow, `allOf` with `additionalProperties`

> The `address` schemas and examples are adapted from the Stack Overflow question and answers below and are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), not MIT. See [NOTICE](NOTICE) for authors, licenses and changes.

[Stack Overflow 22689900](https://stackoverflow.com/questions/22689900/json-schema-allof-with-additionalproperties) asks the same thing in its smallest form: `shipping_address` extends the `address` definition with a required `type` via `allOf`, and adding `additionalProperties: false` next to `allOf` then rejects **every** address, because `additionalProperties` only sees the `properties` next to it, not those inside `allOf`.

Each schema from the question and its answers is its own suite, translated to 2020-12 (`definitions` → `$defs`). The six numbered suites share the same instance files (the question's instance, unknown properties, a missing `type`, and so on). What differs is which of them land in `valid/` and `invalid/`:

| Suite | Schema variant | Result |
|---|---|---|
| `address/v1` | The question's schema | valid, but unknown properties in `shipping_address` slip through |
| `address/v2` | The asker's attempt: `additionalProperties: false` next to `allOf` | every `shipping_address` is rejected, even the question's valid instance |
| `address/v3` | `additionalProperties: false` inside the `address` definition | `billing_address` is closed, but `shipping_address` can no longer add `type` |
| `address/v4` | Answers [22693428](https://stackoverflow.com/a/22693428) / [38719753](https://stackoverflow.com/a/38719753): move `type` up, repeat inherited names as `{}` stubs | works in draft-04, but every name is listed twice |
| `address/v5` | Answer [24365393](https://stackoverflow.com/a/24365393): close `billing_address` and `shipping_address` separately, each with stubs and its own `required` | works, and closes `billing_address` too; the answer's missing commas are fixed |
| `address/v6` | Answers [23001194](https://stackoverflow.com/a/23001194) / [72727053](https://stackoverflow.com/a/72727053): `unevaluatedProperties: false` next to `allOf` (2019-09+) | works: properties evaluated inside `allOf` count, no name is repeated |
| **`address/suggested`** | v6, written the 2020-12 way, with the same rule as `ui`: open base, closed concrete types | **recommended**, see below |

`schema/address.schema-suggested.json` goes one step beyond v6:
- `billingAddress` and `shippingAddress` are named types in `$defs`. Each one `$ref`s the open `address` base and adds its own keywords next to the `$ref` (2019-09+). The `allOf` wrapper is no longer needed.
- Both are closed with `unevaluatedProperties: false`. So `billing_address` rejects unknown properties and `type` too, which v6 accepts.
- The root object is closed with `additionalProperties: false`. Nothing is inherited there, so the classic keyword is enough. An unknown top-level property such as `phone` is rejected.

Its examples are those of v6, plus `root-unknown-property.json`. `billing-unknown-property.json` and `billing-with-type.json` move to `invalid/`.

Unlike the original, every subschema that uses `properties`/`required` states `"type": "object"`, as ajv's strict mode requires (see below); this does not change what is valid. The address suites need no test code of their own: the generic tests run them.

## Notes / limits

- ajv's strict mode (`strictTypes`) demands an explicit `"type": "object"` wherever `required`/`properties` are used, even if the type already comes in via `$ref` or the schema is an `if` condition. The schema therefore states it explicitly; this does not change what is valid.
- The validators report slightly different *extra* errors (ajv adds a summary `if` error; Python jsonschema and the Rust crate additionally report properties of a failed base as unevaluated). The expectations only list the root-cause errors, which all of them report identically.
- Adding a new `ui` component type means touching the schema in three places: its `$def`, the `type` enum in the base, and a dispatch branch in `anyComponent`.

## License

The code, the `ui` schemas and their examples are licensed under the [MIT License](LICENSE).

The `address` schemas (`schema/address.schema-*.json`) and examples (`examples/address/`) are adapted from [Stack Overflow 22689900](https://stackoverflow.com/questions/22689900) and its answers by lm., cloudfeet, fge, Yves M., Ted Epstein and myol. They are licensed under [CC BY-SA 4.0](LICENSE-CC-BY-SA-4.0.txt). [NOTICE](NOTICE) lists each original post, its license and the changes made.
