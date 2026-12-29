//! What a test found on disk: the files a command left under a temp root.
//! The tests assert on it; the domain crates never touch files.
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};

/// The files under `dir`, recursively (none when it does not exist).
#[must_use]
pub fn files_under(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                files_under(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

/// The keyframe files of the store at `root`.
#[must_use]
pub fn keyframe_files(root: &Path) -> usize {
    files_under(root)
        .iter()
        .filter(|path| {
            path.components()
                .any(|part| part.as_os_str() == "keyframes")
        })
        .count()
}

/// The entries directly under `dir`.
#[must_use]
pub fn entries(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, Iterator::count)
}
