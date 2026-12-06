//! Helpers that create files in a temporary directory and run the check on them.
#![allow(clippy::expect_used, clippy::missing_panics_doc, dead_code)]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process,
};

/// Prepares a working directory for each test and creates `files` in it as empty files.
///
/// `CARGO_TARGET_TMPDIR` lives under `target/`, which the repository's `.gitignore` excludes, so
/// this uses the system temporary directory instead.
pub fn tree(name: &str, files: &[&str]) -> PathBuf {
    let root = env::temp_dir().join(format!("conceptory-files-{}-{name}", process::id()));
    let _ = fs::remove_dir_all(&root);
    for file in files {
        write(&root, file, "");
    }
    fs::create_dir_all(&root).expect("can create the working directory");
    root
}

/// Writes `content` to `file` under `root`.
pub fn write(root: &Path, file: &str, content: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().expect("file has a parent directory"))
        .expect("can create the directory");
    fs::write(&path, content).expect("can write the file");
}

/// Runs the check and returns the reported paths relative to `root`, with their rules.
pub fn diagnostics(root: &Path, excludes: &[&str]) -> Vec<(String, &'static str)> {
    let excludes: Vec<String> = excludes.iter().map(ToString::to_string).collect();
    conceptory_files::check(root, &excludes)
        .expect("check succeeds")
        .into_iter()
        .map(|diagnostic| {
            let path = Path::new(&diagnostic.path)
                .strip_prefix(root)
                .expect("diagnostic path is under root")
                .display()
                .to_string();
            (path, diagnostic.rule)
        })
        .collect()
}

/// Runs the check and returns the reported paths relative to `root`.
pub fn violations(root: &Path, excludes: &[&str]) -> Vec<String> {
    diagnostics(root, excludes)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}
