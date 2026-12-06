//! Helpers shared by the tests of the server's modules.
#![allow(
    clippy::missing_panics_doc,
    reason = "tests report failures by panicking"
)]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process,
};

/// Creates an OKF bundle with one document, `a.md`, in a separate temporary directory for each
/// test.
pub fn bundle(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("conceptory-server-{}-{name}", process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("can create the directory");
    fs::write(
        root.join("index.md"),
        "---\nokf_version: \"0.3\"\n---\n\n# Root\n",
    )
    .expect("can write the file");
    write_a(&root, "");
    root
}

/// Rewrites `a.md` in a bundle from [`bundle`] with `body` under its heading.
pub fn write_a(root: &Path, body: &str) {
    fs::write(
        root.join("a.md"),
        format!("---\ntype: Note\n---\n\n# A\n{body}"),
    )
    .expect("can write the file");
}
