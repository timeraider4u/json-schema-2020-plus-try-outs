//! Stack Overflow 22689900 "JSON schema: allOf with additionalProperties", checked with the Rust
//! `jsonschema` crate. Runs the shared, data-driven suite in
//! stackoverflow/22689900-allof-additionalproperties.json (also run by
//! tests/test_so_allof_additional_properties.py and tests/so-allof-additional-properties.ajv.test.mjs).
//!
//! Run with:  cargo test   (inside rust/)

use serde_json::Value;
use ui_schema_check::{compile, errors_of, read_json, root};

fn groups() -> Vec<Value> {
    let suite = read_json(
        root()
            .join("stackoverflow")
            .join("22689900-allof-additionalproperties.json"),
    );
    suite["groups"].as_array().expect("'groups' is an array").clone()
}

#[test]
fn suite_is_not_empty() {
    let groups = groups();
    assert!(!groups.is_empty());
    for group in &groups {
        assert!(
            !group["tests"].as_array().unwrap().is_empty(),
            "{}",
            group["description"]
        );
    }
}

#[test]
fn schemas_are_valid_2020_12() {
    for group in groups() {
        assert_eq!(
            group["schema"]["$schema"], "https://json-schema.org/draft/2020-12/schema",
            "{}",
            group["description"]
        );
        // `compile` checks the 2020-12 metaschema before compiling.
        if let Err(e) = compile(&group["schema"]) {
            panic!("{}: {e}", group["description"]);
        }
    }
}

#[test]
fn cases() {
    let mut failures = Vec::new();
    for group in groups() {
        let v = compile(&group["schema"]).unwrap();
        for case in group["tests"].as_array().unwrap() {
            let name = format!("{} / {}", group["description"], case["description"]);
            let actual: Vec<(String, String)> = errors_of(&v, &case["data"])
                .into_iter()
                .map(|e| (e.instance_path, e.keyword))
                .collect();
            if case["valid"].as_bool().unwrap() {
                if !actual.is_empty() {
                    failures.push(format!("{name}: should be valid, got {actual:?}"));
                }
                continue;
            }
            if actual.is_empty() {
                failures.push(format!("{name}: should be INVALID but validated"));
            }
            for want in case["errors"].as_array().into_iter().flatten() {
                let want = (
                    want["instancePath"].as_str().unwrap().to_owned(),
                    want["keyword"].as_str().unwrap().to_owned(),
                );
                if !actual.contains(&want) {
                    failures.push(format!("{name}: expected {want:?}, got {actual:?}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
