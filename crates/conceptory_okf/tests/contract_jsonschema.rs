//! Pins how frontmatter is validated against the schemas of types, which jsonschema decides.
//!
//! The tests pin where each violation is reported rather than how jsonschema words it.
// renovate-automerge: jsonschema
#![allow(clippy::expect_used, clippy::missing_panics_doc)]

use std::path::Path;

use conceptory_okf::Diagnostic;

/// The diagnostics on `file` in the fixture's bundle, as `(rule, message)`
fn diagnostics(file: &str) -> Vec<(&'static str, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/contract-jsonschema");
    let loaded = conceptory_okf::load(std::slice::from_ref(&root)).expect("can load the fixture");
    let mut diagnostics: Vec<_> = conceptory_okf::check(&loaded)
        .into_iter()
        .filter(|diagnostic| Path::new(&diagnostic.path) == root.join(file))
        .map(|Diagnostic { rule, message, .. }| (rule, message))
        .collect();
    diagnostics.sort();
    diagnostics
}

/// The parts of the frontmatter that the diagnostics on `file` point at
fn locations(file: &str) -> Vec<String> {
    diagnostics(file)
        .into_iter()
        .map(|(rule, message)| {
            assert_eq!(rule, "schema", "{message}");
            message
                .split_once(": ")
                .expect("message starts with its location")
                .0
                .to_owned()
        })
        .collect()
}

#[test]
fn definitions_and_conforming_documents_pass() {
    // The type's schema refers to the shared schema by its URI and to its own $defs, and allows
    // the extension keys of other producers.
    assert_eq!(diagnostics("types/item.md"), []);
    assert_eq!(diagnostics("items/valid.md"), []);
}

#[test]
fn violations_of_the_type_are_reported_at_their_keys() {
    // The minimum comes from $defs, and the format is validated.
    assert_eq!(locations("items/wrong-values.md"), [
        "frontmatter/since",
        "frontmatter/size"
    ]);
}

#[test]
fn keys_that_no_schema_defines_are_reported_except_other_producers_extensions() {
    let diagnostics = diagnostics("items/extra-keys.md");
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let (rule, message) = diagnostics.first().expect("one diagnostic");
    assert_eq!(*rule, "schema");
    assert!(message.starts_with("frontmatter: "), "{message}");
    assert!(message.contains("'owner'"), "{message}");
    assert!(message.contains("x-conceptory-owner"), "{message}");
    assert!(!message.contains("x-acme-owner"), "{message}");
}

#[test]
fn violations_of_the_shared_schema_are_reported_without_unevaluated_keys() {
    assert_eq!(locations("items/shared-violation.md"), [
        "frontmatter/generated/at"
    ]);
}
