// Automated proof, using ajv, that schema/ui.schema.json models component "inheritance" correctly.
// Mirrors tests/test_ui_schema.py (Python/jsonschema) and shares examples/expected-errors.json with it.
//
// Run with:  npm test

import { test, describe } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const readJson = (...p) => JSON.parse(fs.readFileSync(path.join(ROOT, ...p), "utf8"));
const listJson = (dir) => fs.readdirSync(path.join(ROOT, dir)).filter((f) => f.endsWith(".json")).sort();

const SCHEMA = readJson("schema", "ui.schema.json");
const EXPECTED_ERRORS = Object.fromEntries(
  Object.entries(readJson("examples", "expected-errors.json")).filter(([k]) => !k.startsWith("$")),
);

/** Fresh ajv per schema: ajv refuses to register the same $id twice. strict mode on = fail on sloppy schemas. */
function compile(schema = SCHEMA) {
  return new Ajv2020({ allErrors: true, strict: true }).compile(schema);
}

function errorsOf(validate, instance) {
  return validate(instance) ? [] : validate.errors;
}

describe("schema is a valid 2020-12 schema", () => {
  test("declares draft 2020-12", () => {
    assert.equal(SCHEMA.$schema, "https://json-schema.org/draft/2020-12/schema");
  });

  test("passes the 2020-12 metaschema", () => {
    const ajv = new Ajv2020({ strict: true });
    assert.ok(ajv.validateSchema(SCHEMA), ajv.errorsText());
  });

  test("compiles in ajv strict mode", () => {
    assert.doesNotThrow(() => compile());
  });
});

describe("example files", () => {
  const validate = compile();

  test("example dirs are not empty", () => {
    assert.ok(listJson("examples/valid").length > 0);
    assert.ok(listJson("examples/invalid").length > 0);
  });

  for (const file of listJson("examples/valid")) {
    test(`valid/${file} passes`, () => {
      assert.deepEqual(errorsOf(validate, readJson("examples", "valid", file)), []);
    });
  }

  test("every invalid example has an expectation", () => {
    assert.deepEqual(
      listJson("examples/invalid"),
      Object.keys(EXPECTED_ERRORS).sort(),
      "keep examples/expected-errors.json in sync with examples/invalid/",
    );
  });

  for (const [file, expected] of Object.entries(EXPECTED_ERRORS).sort()) {
    test(`invalid/${file} fails for the expected reason`, () => {
      const actual = errorsOf(validate, readJson("examples", "invalid", file));
      assert.ok(actual.length > 0, `${file} should be INVALID but validated`);
      for (const want of expected) {
        assert.ok(
          actual.some((e) => e.instancePath === want.instancePath && e.keyword === want.keyword),
          `${file}: expected ${JSON.stringify(want)}, got ${JSON.stringify(actual.map(({ instancePath, keyword }) => ({ instancePath, keyword })))}`,
        );
      }
    });
  }

  test("label without text reports the missing 'text' property", () => {
    const errors = errorsOf(validate, readJson("examples", "invalid", "label-missing-text.json"));
    assert.ok(errors.some((e) => e.keyword === "required" && e.params.missingProperty === "text"));
  });
});

describe("inheritance semantics", () => {
  const validate = compile();
  const child = (component) => ({ children: [component] });
  const assertValid = (instance) => assert.deepEqual(errorsOf(validate, instance), []);
  const assertInvalid = (instance) => assert.equal(validate(instance), false);

  test("label inherits base fields, which stay mandatory", () => {
    assertValid(child({ type: "label", name: "l", visible: true, text: "t" }));
    assertInvalid(child({ type: "label", visible: true, text: "t" }));
    assertInvalid(child({ type: "label", name: "l", text: "t" }));
  });

  test("subtype fields do not leak across siblings", () => {
    assertInvalid(child({ type: "button", name: "b", visible: true, caption: "c", text: "t" }));
    assertInvalid(child({ type: "label", name: "l", visible: true, text: "t", caption: "c" }));
  });

  test("a label satisfying only the base is rejected", () => {
    assertInvalid(child({ type: "label", name: "l", visible: true }));
  });

  test("textbox has no extra mandatory fields", () => {
    assertValid(child({ type: "textbox", name: "t", visible: true }));
  });

  test("empty name is rejected", () => {
    assertInvalid(child({ type: "textbox", name: "", visible: true }));
  });
});

describe("why unevaluatedProperties is needed (negative controls)", () => {
  const sampleLabel = { children: [{ type: "label", name: "l", visible: true, text: "t" }] };
  const labelWithForeignField = { children: [{ type: "label", name: "l", visible: true, text: "t", caption: "x" }] };

  test("without unevaluatedProperties, subtypes are not closed", () => {
    const schema = structuredClone(SCHEMA);
    delete schema.$defs.label.unevaluatedProperties;
    assert.equal(compile(schema)(labelWithForeignField), true, "without the keyword, unknown fields slip through");
  });

  test("additionalProperties breaks inheritance", () => {
    // The draft-07 way: additionalProperties only sees the *local* properties,
    // so inherited name/visible are rejected even on a perfectly good label.
    const schema = structuredClone(SCHEMA);
    delete schema.$defs.label.unevaluatedProperties;
    schema.$defs.label.additionalProperties = false;
    const errors = errorsOf(compile(schema), sampleLabel);
    assert.ok(errors.some((e) => e.keyword === "additionalProperties"));
  });
});
