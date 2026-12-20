//! Shared helpers for validating JSON against `schema/ui.schema.json` with the Rust `jsonschema` crate.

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

pub fn schema() -> Value {
    read_json(root().join("schema").join("ui.schema.json"))
}

/// Compile a schema as draft 2020-12, checking it against the metaschema first.
pub fn compile(schema: &Value) -> Result<Validator, String> {
    jsonschema::draft202012::meta::validate(schema).map_err(|e| format!("not a valid 2020-12 schema: {e}"))?;
    jsonschema::draft202012::new(schema).map_err(|e| format!("cannot compile schema: {e}"))
}

/// A validation error reduced to what `examples/expected-errors.json` compares:
/// JSON Pointer to the failing value, failing keyword, and a human-readable message.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Error {
    pub instance_path: String,
    pub keyword: String,
    pub message: String,
}

/// All errors, sorted and de-duplicated (the base `component` is reached twice:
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

/// `*.json` file names in a directory below the repository root, sorted.
pub fn list_json(dir: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root().join(dir))
        .unwrap_or_else(|e| panic!("cannot list {dir}: {e}"))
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
