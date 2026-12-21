// Stack Overflow 22689900 "JSON schema: allOf with additionalProperties", checked with ajv.
// Runs the shared, data-driven suite in stackoverflow/22689900-allof-additionalproperties.json
// (also run by tests/test_so_allof_additional_properties.py and rust/tests/so_allof_additional_properties.rs).
//
// Run with:  npm test

import { test, describe } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SUITE = JSON.parse(
  fs.readFileSync(path.join(ROOT, "stackoverflow", "22689900-allof-additionalproperties.json"), "utf8"),
);

// The question's schemas are kept as written, so the allOf branch { properties: { type: ... } } has no
// "type": "object". ajv's strictTypes would reject that; every other strict check stays on.
const newAjv = () => new Ajv2020({ allErrors: true, strict: true, strictTypes: false });

test("suite is not empty", () => {
  assert.ok(SUITE.groups.length > 0);
  for (const group of SUITE.groups) assert.ok(group.tests.length > 0, group.description);
});

for (const group of SUITE.groups) {
  describe(group.description, () => {
    test("schema is a valid 2020-12 schema", () => {
      assert.equal(group.schema.$schema, "https://json-schema.org/draft/2020-12/schema");
      const ajv = newAjv();
      assert.ok(ajv.validateSchema(group.schema), ajv.errorsText());
    });

    const validate = newAjv().compile(group.schema);
    for (const c of group.tests) {
      test(c.description, () => {
        const actual = validate(c.data) ? [] : validate.errors;
        if (c.valid) {
          assert.deepEqual(actual, [], "should be valid");
          return;
        }
        assert.ok(actual.length > 0, "should be INVALID but validated");
        for (const want of c.errors ?? []) {
          assert.ok(
            actual.some((e) => e.instancePath === want.instancePath && e.keyword === want.keyword),
            `expected ${JSON.stringify(want)}, got ${JSON.stringify(actual.map(({ instancePath, keyword }) => ({ instancePath, keyword })))}`,
          );
        }
      });
    }
  });
}
