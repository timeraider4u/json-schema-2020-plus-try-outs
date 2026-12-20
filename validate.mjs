#!/usr/bin/env node
// Validate JSON files against schema/ui.schema.json (JSON Schema 2020-12) using ajv.
//
// Usage:
//   node validate.mjs FILE [FILE ...]
//   node validate.mjs --demo      # validate everything below examples/
//
// Exit code: 0 if every file is valid, 1 otherwise.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const schema = JSON.parse(fs.readFileSync(path.join(ROOT, "schema", "ui.schema.json"), "utf8"));
// strict: fail loudly on schema problems; allErrors: report everything, not just the first error.
const validate = new Ajv2020({ allErrors: true, strict: true }).compile(schema);

function validateFile(file) {
  const instance = JSON.parse(fs.readFileSync(file, "utf8"));
  const rel = path.relative(ROOT, file);
  if (validate(instance)) {
    console.log(`  VALID    ${rel}`);
    return true;
  }
  console.log(`  INVALID  ${rel}`);
  // Skip ajv's summary error for a failed if/then ("must match \"then\" schema"); the real cause is listed anyway.
  // De-duplicate: the base 'component' schema is reached twice (via 'anyComponent' and via the subtype's $ref).
  const lines = new Set();
  for (const e of validate.errors.filter((e) => e.keyword !== "if")) {
    const where = e.instancePath || "(root)";
    const extra = e.params.additionalProperty ?? e.params.unevaluatedProperty;
    lines.add(`             - ${where}: [${e.keyword}] ${e.message}${extra ? ` ('${extra}')` : ""}`);
  }
  lines.forEach((line) => console.log(line));
  return false;
}

const args = process.argv.slice(2);
if (args.length === 0) {
  console.log("usage: node validate.mjs FILE [FILE ...] | --demo");
  process.exit(2);
}

let files = args.map((f) => path.resolve(f));
if (args.length === 1 && args[0] === "--demo") {
  files = [];
  for (const group of ["valid", "invalid"]) {
    const dir = path.join(ROOT, "examples", group);
    files.push(...fs.readdirSync(dir).filter((f) => f.endsWith(".json")).sort().map((f) => path.join(dir, f)));
  }
}

const results = files.map(validateFile);
process.exit(results.every(Boolean) ? 0 : 1);
