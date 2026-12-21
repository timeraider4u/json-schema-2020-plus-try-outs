// Every test suite below examples/ (e.g. examples/ui/v3/, examples/address/v1/): its schema is valid 2020-12,
// valid examples pass, invalid ones fail for the expected reason.
// Mirrors tests/test_suites.py (Python jsonschema) and rust/tests/suites.rs (Rust jsonschema crate).
//
// Run with:  npm test

import { test, describe } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { ROOT, brief, compile, errorsOf, expectedErrors, hasError, listJson, loadSchema, newAjv, readJson, schemaPath, suites } from "./ajv-common.mjs";

test("there are suites", () => {
  assert.ok(suites().length > 0);
});

for (const suite of suites()) {
  describe(`${suite}: ${schemaPath(suite)}`, () => {
    test("schema file exists", () => {
      assert.ok(fs.existsSync(path.join(ROOT, schemaPath(suite))));
    });

    const schema = loadSchema(suite);

    test("declares draft 2020-12", () => {
      assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema");
    });

    test("passes the 2020-12 metaschema", () => {
      const ajv = newAjv();
      assert.ok(ajv.validateSchema(schema), ajv.errorsText());
    });

    test("compiles in ajv strict mode", () => {
      assert.doesNotThrow(() => compile(schema));
    });
  });

  describe(`${suite}: example files`, () => {
    const validate = compile(loadSchema(suite));
    const expected = expectedErrors(suite);

    test("example dirs are not empty", () => {
      assert.ok(listJson("examples", suite, "valid").length > 0);
      assert.ok(listJson("examples", suite, "invalid").length > 0);
    });

    for (const file of listJson("examples", suite, "valid")) {
      test(`valid/${file} passes`, () => {
        assert.deepEqual(errorsOf(validate, readJson("examples", suite, "valid", file)), []);
      });
    }

    test("every invalid example has an expectation", () => {
      assert.deepEqual(
        listJson("examples", suite, "invalid"),
        Object.keys(expected).sort(),
        `keep examples/${suite}/expected-errors.json in sync with examples/${suite}/invalid/`,
      );
    });

    for (const [file, wanted] of Object.entries(expected).sort()) {
      test(`invalid/${file} fails for the expected reason`, () => {
        const actual = errorsOf(validate, readJson("examples", suite, "invalid", file));
        assert.ok(actual.length > 0, `${file} should be INVALID but validated`);
        for (const want of wanted) {
          assert.ok(
            hasError(actual, want.instancePath, want.keyword),
            `${file}: expected ${JSON.stringify(want)}, got ${brief(actual)}`,
          );
        }
      });
    }
  });
}
