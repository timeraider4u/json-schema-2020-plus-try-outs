//! Validate JSON files against schema/ui.schema.json (JSON Schema 2020-12) using the Rust `jsonschema` crate.
//!
//! Usage:
//!   cargo run -- FILE [FILE ...]
//!   cargo run -- --demo      # validate everything below examples/
//!
//! Exit code: 0 if every file is valid, 1 if any is invalid, 2 on usage errors.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ui_schema_check::{compile, errors_of, list_json, read_json, root, schema};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: ui-schema-check FILE [FILE ...] | --demo");
        return ExitCode::from(2);
    }

    let validator = match compile(&schema()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    let files: Vec<PathBuf> = if args == ["--demo"] {
        ["valid", "invalid"]
            .iter()
            .flat_map(|group| {
                let dir = format!("examples/{group}");
                list_json(&dir).into_iter().map(move |f| root().join(&dir).join(f))
            })
            .collect()
    } else {
        args.iter().map(PathBuf::from).collect()
    };

    let mut all_valid = true;
    for file in &files {
        let errors = errors_of(&validator, &read_json(file));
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
    if all_valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Path relative to the repository root when possible, like the Python and Node CLIs print it.
fn display_path(file: &Path) -> String {
    let abs = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let root = std::fs::canonicalize(root()).unwrap_or_else(|_| root());
    abs.strip_prefix(&root).unwrap_or(&abs).display().to_string()
}
