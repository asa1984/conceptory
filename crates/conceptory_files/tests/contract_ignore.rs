//! Pins which files the file name check walks, which ignore decides.
// renovate-automerge: ignore
#![allow(clippy::expect_used, clippy::missing_panics_doc)]

mod common;

use common::{tree, violations, write};

#[test]
fn walks_hidden_files_and_directories_but_not_git() {
    let root = tree("ignore-hidden", &[
        ".hidden.yml",
        ".config/a.yml",
        ".git/b.yml",
    ]);
    assert_eq!(violations(&root, &[]), [".config/a.yml", ".hidden.yml"]);
}

#[test]
fn applies_gitignore_outside_a_git_repository() {
    let root = tree("ignore-gitignore", &[
        "ignored.yml",
        "build/output.yml",
        "kept.yml",
    ]);
    write(&root, ".gitignore", "ignored.yml\nbuild/\n");
    assert_eq!(violations(&root, &[]), ["kept.yml"]);
}

#[test]
fn applies_nested_gitignore_relative_to_its_directory() {
    let root = tree("ignore-nested", &["a.yml", "sub/a.yml", "sub/deeper/a.yml"]);
    write(&root, "sub/.gitignore", "/a.yml\n");
    assert_eq!(violations(&root, &[]), ["a.yml", "sub/deeper/a.yml"]);
}

#[test]
fn negated_gitignore_pattern_keeps_files() {
    let root = tree("ignore-negation", &["a.yml", "b.yml"]);
    write(&root, ".gitignore", "*.yml\n!b.yml\n");
    assert_eq!(violations(&root, &[]), ["b.yml"]);
}
