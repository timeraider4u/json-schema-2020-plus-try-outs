// Helpers shared by the ajv test suites.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
export const readJson = (...p) => JSON.parse(fs.readFileSync(path.join(ROOT, ...p), "utf8"));
export const listJson = (...dir) =>
  fs.readdirSync(path.join(ROOT, ...dir)).filter((f) => f.endsWith(".json")).sort();

/** Ids of all test suites: paths below examples/ of folders that contain valid/, e.g. 'ui/v3', 'address/v1'. */
export const suites = () =>
  fs
    .readdirSync(path.join(ROOT, "examples"), { recursive: true })
    .map((p) => p.split(path.sep).join("/"))
    .filter((p) => p.endsWith("/valid") && fs.statSync(path.join(ROOT, "examples", p)).isDirectory())
    .map((p) => p.slice(0, -"/valid".length))
    .sort();

/** 'ui/v3' -> schema/ui.schema-v3.json, 'address/v1' -> schema/address.schema-v1.json (relative to the repository root). */
export function schemaPath(suite) {
  const [domain, ...variant] = suite.split("/");
  return path.join("schema", `${domain}.schema${variant.map((v) => `-${v}`).join("")}.json`);
}

export const loadSchema = (suite) => readJson(schemaPath(suite));

/** examples/SUITE/expected-errors.json without "$comment" etc.; shared with the Python and Rust suites. */
export const expectedErrors = (suite) =>
  Object.fromEntries(
    Object.entries(readJson("examples", suite, "expected-errors.json")).filter(([k]) => !k.startsWith("$")),
  );

/** strict mode on = fail on sloppy schemas. A fresh ajv per schema: ajv refuses to register the same $id twice. */
export const newAjv = () => new Ajv2020({ allErrors: true, strict: true });
export const compile = (schema) => newAjv().compile(schema);

export function errorsOf(validate, instance) {
  return validate(instance) ? [] : validate.errors;
}

/** Does `errors` contain one at JSON Pointer `instancePath` for `keyword`? */
export const hasError = (errors, instancePath, keyword) =>
  errors.some((e) => e.instancePath === instancePath && e.keyword === keyword);

export const brief = (errors) => JSON.stringify(errors.map(({ instancePath, keyword }) => ({ instancePath, keyword })));
