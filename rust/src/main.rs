//! Validate JSON files against the schemas in schema/ (JSON Schema 2020-12) using the Rust `jsonschema` crate.
//!
//! Test suites are grouped by domain below examples/. A suite is a folder with valid/ and invalid/ examples
//! (plus invalid/'s expected-errors.json); its schema is found by its path:
//!   examples/ui/v3/       ->  schema/ui.schema-v3.json
//!   examples/address/v1/  ->  schema/address.schema-v1.json
//!
//! Usage:
//!   cargo run                                    # validate the examples of every suite
//!   cargo run -- --schema SUITE FILE [FILE ...]  # e.g. --schema ui/v3, --schema address/v6
//!
//! Exit code: 0 if every file is valid, 1 if any is invalid, 2 on usage errors.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jsonschema::Validator;
use schema_check::{compile, errors_of, list_json, read_json, root, schema, schema_path, suites};

const USAGE: &str = "usage: schema-check [--schema SUITE FILE [FILE ...]]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (suite, files) = match args.as_slice() {
        [] => return validate_all(),
        [flag, suite, files @ ..] if flag == "--schema" && !files.is_empty() => (suite.as_str(), files),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if !schema_path(suite).is_file() {
        eprintln!(
            "unknown suite '{suite}': no {} (known: {})",
            display_path(&schema_path(suite)),
            suites().join(", ")
        );
        return ExitCode::from(2);
    }
    let Some(validator) = validator(suite) else {
        return ExitCode::from(2);
    };
    let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    exit_code(validate_files(&validator, &files))
}

fn validate_all() -> ExitCode {
    let mut all_valid = true;
    for suite in suites() {
        let Some(validator) = validator(&suite) else {
            return ExitCode::from(2);
        };
        println!("\n[{suite}] {}", display_path(&schema_path(&suite)));
        for group in ["valid", "invalid"] {
            let dir = Path::new("examples").join(&suite).join(group);
            println!("{}/", dir.display());
            let files: Vec<PathBuf> = list_json(&dir).into_iter().map(|f| root().join(&dir).join(f)).collect();
            all_valid &= validate_files(&validator, &files);
        }
    }
    exit_code(all_valid)
}

fn validator(suite: &str) -> Option<Validator> {
    compile(&schema(suite))
        .map_err(|e| eprintln!("{}: {e}", display_path(&schema_path(suite))))
        .ok()
}

fn exit_code(all_valid: bool) -> ExitCode {
    if all_valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Print VALID/INVALID (plus errors) per file; true if all are valid.
fn validate_files(validator: &Validator, files: &[PathBuf]) -> bool {
    let mut all_valid = true;
    for file in files {
        let errors = errors_of(validator, &read_json(file));
        let shown = display_path(file);
        if errors.is_empty() {
            println!("  VALID    {shown}");
        } else {
            all_valid = false;
            println!("  INVALID  {shown}");
            for e in errors {
                let at = if e.instance_path.is_empty() {
                    "(root)"
                } else {
                    &e.instance_path
                };
                println!("             - {at}: [{}] {}", e.keyword, e.message);
            }
        }
    }
    all_valid
}

/// Path relative to the repository root when possible, like the Python and Node CLIs print it.
fn display_path(file: &Path) -> String {
    let abs = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let root = std::fs::canonicalize(root()).unwrap_or_else(|_| root());
    abs.strip_prefix(&root).unwrap_or(&abs).display().to_string()
}
