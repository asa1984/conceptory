//! Pins how the patterns of the file name check match paths, which globset decides.
// renovate-automerge: globset
#![allow(clippy::expect_used, clippy::missing_panics_doc)]

mod common;

use common::{diagnostics, tree, violations, write};

#[test]
fn star_in_exclude_crosses_directories() {
    let root = tree("globset-star", &[
        "vendor/a.yml",
        "vendor/nested/b.yml",
        "kept.yml",
    ]);
    assert_eq!(violations(&root, &["vendor/*"]), ["kept.yml"]);
}

#[test]
fn double_star_matches_zero_or_more_directories() {
    let root = tree("globset-double-star", &[
        "__snapshots__/rule-snapshot.yml",
        "rules/__snapshots__/rule-snapshot.yml",
        "rules/__snapshots__/typescript/rule-snapshot.yml",
        "rules/__snapshots__/rule.yml",
    ]);
    assert_eq!(violations(&root, &[]), ["rules/__snapshots__/rule.yml"]);
}

#[test]
fn excludes_are_case_sensitive() {
    let root = tree("globset-case", &["lower.yml", "UPPER.YML"]);
    assert_eq!(violations(&root, &["*.yml"]), ["UPPER.YML"]);
}

#[test]
fn workflow_pattern_matches_both_extensions_but_not_subdirectories() {
    let root = tree("globset-workflows", &[]);
    write(&root, ".github/workflows/a.yaml", "on: push\n");
    write(&root, ".github/workflows/b.yml", "on: push\n");
    write(&root, ".github/workflows/nested/c.yaml", "on: push\n");
    assert_eq!(diagnostics(&root, &[]), [
        (".github/workflows/a.yaml".to_owned(), "workflow-name"),
        (".github/workflows/b.yml".to_owned(), "workflow-name"),
        (".github/workflows/b.yml".to_owned(), "yaml-extension"),
    ]);
}
