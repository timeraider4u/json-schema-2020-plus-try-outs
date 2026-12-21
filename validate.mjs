#!/usr/bin/env node
// Validate JSON files against the schemas in schema/ (JSON Schema 2020-12) using ajv.
//
// Test suites are grouped by domain below examples/. A suite is a folder with valid/ and invalid/ examples
// (plus invalid/'s expected-errors.json); its schema is found by its path:
//   examples/ui/v3/       ->  schema/ui.schema-v3.json
//   examples/address/v1/  ->  schema/address.schema-v1.json
//
// Usage:
//   node validate.mjs                                  # validate the examples of every suite
//   node validate.mjs --schema SUITE FILE [FILE ...]   # e.g. --schema ui/v3, --schema address/v6
//
// Exit code: 0 if every file is valid, 1 otherwise, 2 on usage errors.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const EXAMPLES_DIR = path.join(ROOT, "examples");
const USAGE = "usage: node validate.mjs [--schema SUITE FILE [FILE ...]]";

/** Ids of all test suites: paths below examples/ of folders that contain valid/, e.g. 'ui/v3', 'address/v1'. */
const suites = () =>
  fs
    .readdirSync(EXAMPLES_DIR, { recursive: true })
    .map((p) => p.split(path.sep).join("/"))
    .filter((p) => p.endsWith("/valid") && fs.statSync(path.join(EXAMPLES_DIR, p)).isDirectory())
    .map((p) => p.slice(0, -"/valid".length))
    .sort();

/** 'ui/v3' -> schema/ui.schema-v3.json, 'address/v1' -> schema/address.schema-v1.json. */
function schemaPath(suite) {
  const [domain, ...variant] = suite.split("/");
  return path.join(ROOT, "schema", `${domain}.schema${variant.map((v) => `-${v}`).join("")}.json`);
}
const listJson = (dir) => fs.readdirSync(dir).filter((f) => f.endsWith(".json")).sort().map((f) => path.join(dir, f));

function compile(suite) {
  const schema = JSON.parse(fs.readFileSync(schemaPath(suite), "utf8"));
  // strict: fail loudly on schema problems; allErrors: report everything, not just the first error.
  return new Ajv2020({ allErrors: true, strict: true }).compile(schema);
}

function validateFile(validate, file) {
  const instance = JSON.parse(fs.readFileSync(file, "utf8"));
  const rel = path.relative(ROOT, file);
  if (validate(instance)) {
    console.log(`  VALID    ${rel}`);
    return true;
  }
  console.log(`  INVALID  ${rel}`);
  // Skip ajv's summary error for a failed if/then ("must match \"then\" schema"); the real cause is listed anyway.
  // De-duplicate: a base schema may be reached twice (ui: via 'anyComponent' and via the subtype's $ref).
  const lines = new Set();
  for (const e of validate.errors.filter((e) => e.keyword !== "if")) {
    const where = e.instancePath || "(root)";
    const extra = e.params.additionalProperty ?? e.params.unevaluatedProperty;
    lines.add(`             - ${where}: [${e.keyword}] ${e.message}${extra ? ` ('${extra}')` : ""}`);
  }
  lines.forEach((line) => console.log(line));
  return false;
}

function validateAll() {
  let allOk = true;
  for (const suite of suites()) {
    const validate = compile(suite);
    console.log(`\n[${suite}] ${path.relative(ROOT, schemaPath(suite))}`);
    for (const group of ["valid", "invalid"]) {
      console.log(`examples/${suite}/${group}/`);
      for (const file of listJson(path.join(EXAMPLES_DIR, suite, group))) allOk = validateFile(validate, file) && allOk;
    }
  }
  return allOk ? 0 : 1;
}

function main(args) {
  if (args.length === 0) return validateAll();
  if (args[0] !== "--schema" || args.length < 3) {
    console.log(USAGE);
    return 2;
  }
  const [suite, ...files] = args.slice(1);
  if (!fs.existsSync(schemaPath(suite))) {
    console.log(`unknown suite '${suite}': no ${path.relative(ROOT, schemaPath(suite))} (known: ${suites().join(", ")})`);
    return 2;
  }
  const validate = compile(suite);
  const results = files.map((f) => validateFile(validate, path.resolve(f)));
  return results.every(Boolean) ? 0 : 1;
}

process.exit(main(process.argv.slice(2)));
