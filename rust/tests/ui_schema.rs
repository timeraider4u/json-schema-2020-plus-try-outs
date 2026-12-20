//! Automated proof, using the Rust `jsonschema` crate, that schema/ui.schema.json models component
//! "inheritance" correctly. Mirrors tests/test_ui_schema.py (Python/jsonschema) and
//! tests/ui-schema.ajv.test.mjs (Node/ajv), and shares examples/expected-errors.json with them.
//!
//! Run with:  cargo test   (inside rust/)

use std::collections::BTreeMap;

use jsonschema::Validator;
use serde_json::{Value, json};
use ui_schema_check::{compile, errors_of, list_json, read_json, root, schema};

fn validator() -> Validator {
    compile(&schema()).expect("schema compiles")
}

/// {file: [(instancePath, keyword), ...]} from examples/expected-errors.json, "$comment" etc. skipped.
fn expected_errors() -> BTreeMap<String, Vec<(String, String)>> {
    let Value::Object(map) = read_json(root().join("examples").join("expected-errors.json")) else {
        panic!("expected-errors.json must be an object");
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

fn child(component: Value) -> Value {
    json!({ "children": [component] })
}

fn assert_valid(v: &Validator, instance: Value) {
    assert_eq!(errors_of(v, &instance), vec![], "{instance} should be valid");
}

fn assert_invalid(v: &Validator, instance: Value) {
    assert!(!v.is_valid(&instance), "{instance} should be INVALID but validated");
}

// --- schema is a valid 2020-12 schema -------------------------------------------------------

#[test]
fn schema_declares_draft_2020_12() {
    assert_eq!(schema()["$schema"], "https://json-schema.org/draft/2020-12/schema");
}

#[test]
fn schema_passes_the_2020_12_metaschema() {
    if let Err(e) = jsonschema::draft202012::meta::validate(&schema()) {
        panic!("{e}");
    }
}

#[test]
fn schema_compiles() {
    validator();
}

// --- example files --------------------------------------------------------------------------

#[test]
fn example_dirs_are_not_empty() {
    assert!(!list_json("examples/valid").is_empty());
    assert!(!list_json("examples/invalid").is_empty());
}

#[test]
fn valid_examples_pass() {
    let v = validator();
    let failures: Vec<String> = list_json("examples/valid")
        .into_iter()
        .filter_map(|file| {
            let errors = errors_of(&v, &read_json(root().join("examples/valid").join(&file)));
            (!errors.is_empty()).then(|| format!("valid/{file}: {errors:#?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_invalid_example_has_an_expectation() {
    let expected: Vec<String> = expected_errors().into_keys().collect();
    assert_eq!(
        list_json("examples/invalid"),
        expected,
        "keep examples/expected-errors.json in sync with examples/invalid/"
    );
}

#[test]
fn invalid_examples_fail_for_the_expected_reason() {
    let v = validator();
    let mut failures = Vec::new();
    for (file, wanted) in expected_errors() {
        let actual: Vec<(String, String)> = errors_of(&v, &read_json(root().join("examples/invalid").join(&file)))
            .into_iter()
            .map(|e| (e.instance_path, e.keyword))
            .collect();
        if actual.is_empty() {
            failures.push(format!("invalid/{file} should be INVALID but validated"));
        }
        for want in &wanted {
            if !actual.contains(want) {
                failures.push(format!("invalid/{file}: expected {want:?}, got {actual:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// --- inheritance rules ----------------------------------------------------------------------

#[test]
fn label_inherits_base_fields_which_stay_mandatory() {
    let v = validator();
    assert_valid(
        &v,
        child(json!({ "type": "label", "name": "l", "visible": true, "text": "t" })),
    );
    assert_invalid(&v, child(json!({ "type": "label", "visible": true, "text": "t" })));
    assert_invalid(&v, child(json!({ "type": "label", "name": "l", "text": "t" })));
}

#[test]
fn subtype_fields_do_not_leak_across_siblings() {
    let v = validator();
    assert_invalid(
        &v,
        child(json!({ "type": "button", "name": "b", "visible": true, "caption": "c", "text": "t" })),
    );
    assert_invalid(
        &v,
        child(json!({ "type": "label", "name": "l", "visible": true, "text": "t", "caption": "c" })),
    );
}

#[test]
fn a_label_satisfying_only_the_base_is_rejected() {
    assert_invalid(
        &validator(),
        child(json!({ "type": "label", "name": "l", "visible": true })),
    );
}

#[test]
fn textbox_has_no_extra_mandatory_fields() {
    assert_valid(
        &validator(),
        child(json!({ "type": "textbox", "name": "t", "visible": true })),
    );
}

#[test]
fn empty_name_is_rejected() {
    assert_invalid(
        &validator(),
        child(json!({ "type": "textbox", "name": "", "visible": true })),
    );
}

// --- why unevaluatedProperties is needed (negative controls) --------------------------------

fn label_without_unevaluated_properties() -> Value {
    let mut schema = schema();
    schema["$defs"]["label"]
        .as_object_mut()
        .unwrap()
        .remove("unevaluatedProperties")
        .expect("label declares unevaluatedProperties");
    schema
}

#[test]
fn without_unevaluated_properties_subtypes_are_not_closed() {
    let v = compile(&label_without_unevaluated_properties()).unwrap();
    let label_with_foreign_field =
        child(json!({ "type": "label", "name": "l", "visible": true, "text": "t", "caption": "x" }));
    assert!(
        v.is_valid(&label_with_foreign_field),
        "without the keyword, unknown fields slip through"
    );
}

#[test]
fn additional_properties_breaks_inheritance() {
    // The draft-07 way: additionalProperties only sees the *local* properties,
    // so inherited name/visible are rejected even on a perfectly good label.
    let mut schema = label_without_unevaluated_properties();
    schema["$defs"]["label"]["additionalProperties"] = json!(false);
    let v = compile(&schema).unwrap();
    let errors = errors_of(
        &v,
        &child(json!({ "type": "label", "name": "l", "visible": true, "text": "t" })),
    );
    assert!(
        errors.iter().any(|e| e.keyword == "additionalProperties"),
        "{errors:#?}"
    );
}
