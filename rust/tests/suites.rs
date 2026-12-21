//! Every test suite below examples/ (e.g. examples/ui/v3/, examples/address/v1/): its schema is valid
//! 2020-12, valid examples pass, invalid ones fail for the expected reason. Mirrors tests/test_suites.py (Python jsonschema) and tests/suites.ajv.test.mjs (ajv).
//!
//! Run with:  cargo test   (inside rust/)

use std::path::Path;

use schema_check::{compile, error_keys, expected_errors, list_json, read_json, root, schema, schema_path, suites};

#[test]
fn there_are_suites() {
    assert!(!suites().is_empty());
}

#[test]
fn every_suite_has_a_schema() {
    for suite in suites() {
        assert!(
            schema_path(&suite).is_file(),
            "missing {}",
            schema_path(&suite).display()
        );
    }
}

#[test]
fn schemas_declare_draft_2020_12() {
    for suite in suites() {
        assert_eq!(
            schema(&suite)["$schema"],
            "https://json-schema.org/draft/2020-12/schema",
            "{suite}"
        );
    }
}

#[test]
fn schemas_pass_the_metaschema_and_compile() {
    for suite in suites() {
        // `compile` checks the 2020-12 metaschema before compiling.
        if let Err(e) = compile(&schema(&suite)) {
            panic!("{suite}: {e}");
        }
    }
}

#[test]
fn example_dirs_are_not_empty() {
    for suite in suites() {
        for group in ["valid", "invalid"] {
            assert!(
                !list_json(Path::new("examples").join(&suite).join(group)).is_empty(),
                "examples/{suite}/{group} is empty"
            );
        }
    }
}

#[test]
fn valid_examples_pass() {
    let mut failures = Vec::new();
    for suite in suites() {
        let v = compile(&schema(&suite)).unwrap();
        let dir = Path::new("examples").join(&suite).join("valid");
        for file in list_json(&dir) {
            let errors = error_keys(&v, &read_json(root().join(&dir).join(&file)));
            if !errors.is_empty() {
                failures.push(format!("{suite}/valid/{file}: {errors:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_invalid_example_has_an_expectation() {
    for suite in suites() {
        let expected: Vec<String> = expected_errors(&suite).into_keys().collect();
        assert_eq!(
            list_json(Path::new("examples").join(&suite).join("invalid")),
            expected,
            "keep examples/{suite}/expected-errors.json in sync with examples/{suite}/invalid/"
        );
    }
}

#[test]
fn invalid_examples_fail_for_the_expected_reason() {
    let mut failures = Vec::new();
    for suite in suites() {
        let v = compile(&schema(&suite)).unwrap();
        let dir = root().join("examples").join(&suite).join("invalid");
        for (file, wanted) in expected_errors(&suite) {
            let actual = error_keys(&v, &read_json(dir.join(&file)));
            if actual.is_empty() {
                failures.push(format!("{suite}/invalid/{file} should be INVALID but validated"));
            }
            for want in &wanted {
                if !actual.contains(want) {
                    failures.push(format!("{suite}/invalid/{file}: expected {want:?}, got {actual:?}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
