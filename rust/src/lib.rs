//! Shared helpers for validating JSON against the schemas in `schema/` with the Rust `jsonschema` crate.
//!
//! Test suites are grouped by domain below `examples/`. A suite is a folder with `valid/` and `invalid/` examples
//! (plus `invalid/`'s `expected-errors.json`); its schema is found by its path:
//! `examples/ui/v3/` -> `schema/ui.schema-v3.json`, `examples/address/v1/` -> `schema/address.schema-v1.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use jsonschema::Validator;
use serde_json::Value;

/// Repository root (this crate lives in `<root>/rust`).
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate has a parent directory")
        .to_path_buf()
}

pub fn read_json(path: impl AsRef<Path>) -> Value {
    let path = path.as_ref();
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{} is not valid JSON: {e}", path.display()))
}

/// Ids of all test suites: paths below `examples/` of folders that contain `valid/`, e.g. `ui/v3`, `address/v1`.
pub fn suites() -> Vec<String> {
    fn walk(dir: &Path, id: &str, out: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display())) {
            let path = entry.expect("readable dir entry").path();
            if !path.is_dir() {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name == "valid" {
                out.push(id.to_owned());
            } else if name != "invalid" {
                let child = if id.is_empty() { name } else { format!("{id}/{name}") };
                walk(&path, &child, out);
            }
        }
    }
    let mut ids = Vec::new();
    walk(&root().join("examples"), "", &mut ids);
    ids.sort();
    ids
}

/// `ui/v3` -> `schema/ui.schema-v3.json`, `address/v1` -> `schema/address.schema-v1.json`.
pub fn schema_path(suite: &str) -> PathBuf {
    let mut parts = suite.split('/');
    let domain = parts.next().unwrap_or_default();
    let variant: String = parts.map(|v| format!("-{v}")).collect();
    root().join("schema").join(format!("{domain}.schema{variant}.json"))
}

pub fn schema(suite: &str) -> Value {
    read_json(schema_path(suite))
}

/// Compile a schema as draft 2020-12, checking it against the metaschema first.
pub fn compile(schema: &Value) -> Result<Validator, String> {
    jsonschema::draft202012::meta::validate(schema).map_err(|e| format!("not a valid 2020-12 schema: {e}"))?;
    jsonschema::draft202012::new(schema).map_err(|e| format!("cannot compile schema: {e}"))
}

/// A validation error reduced to what `examples/<suite>/expected-errors.json` compares:
/// JSON Pointer to the failing value, failing keyword, and a human-readable message.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Error {
    pub instance_path: String,
    pub keyword: String,
    pub message: String,
}

/// All errors, sorted and de-duplicated (a base schema may be reached twice; in the ui schema
/// via `anyComponent` and via the subtype's `$ref`).
pub fn errors_of(validator: &Validator, instance: &Value) -> Vec<Error> {
    let mut errors: Vec<Error> = validator
        .iter_errors(instance)
        .map(|e| Error {
            instance_path: e.instance_path().to_string(),
            keyword: e.kind().keyword().to_string(),
            message: e.to_string(),
        })
        .collect();
    errors.sort();
    errors.dedup();
    errors
}

/// `(instance_path, keyword)` of all errors, the pair `expected-errors.json` compares.
pub fn error_keys(validator: &Validator, instance: &Value) -> Vec<(String, String)> {
    errors_of(validator, instance)
        .into_iter()
        .map(|e| (e.instance_path, e.keyword))
        .collect()
}

/// `*.json` file names in a directory below the repository root, sorted.
pub fn list_json(dir: impl AsRef<Path>) -> Vec<String> {
    let dir = dir.as_ref();
    let mut names: Vec<String> = fs::read_dir(root().join(dir))
        .unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()))
        .map(|entry| {
            entry
                .expect("readable dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".json"))
        .collect();
    names.sort();
    names
}

/// `{file: [(instancePath, keyword), ...]}` from `examples/<suite>/expected-errors.json`,
/// `"$comment"` etc. skipped. Shared with the Python and ajv suites.
pub fn expected_errors(suite: &str) -> BTreeMap<String, Vec<(String, String)>> {
    let Value::Object(map) = read_json(root().join("examples").join(suite).join("expected-errors.json")) else {
        panic!("examples/{suite}/expected-errors.json must be an object");
    };
    map.into_iter()
        .filter(|(file, _)| !file.starts_with('$'))
        .map(|(file, errors)| {
            let wanted = errors
                .as_array()
                .expect("expectation is an array")
                .iter()
                .map(|e| {
                    (
                        e["instancePath"].as_str().unwrap().to_owned(),
                        e["keyword"].as_str().unwrap().to_owned(),
                    )
                })
                .collect();
            (file, wanted)
        })
        .collect()
}
