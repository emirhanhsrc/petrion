//! "Shortcuts" on Windows and Linux are the files the user puts in one folder.

use std::path::PathBuf;
use std::sync::OnceLock;

static FOLDER: OnceLock<PathBuf> = OnceLock::new();

pub fn init(folder: PathBuf) {
    let _ = std::fs::create_dir_all(&folder);
    let _ = FOLDER.set(folder);
}

pub fn folder() -> Option<&'static PathBuf> {
    FOLDER.get()
}

pub fn shortcuts() -> Vec<String> {
    let Some(entries) = folder().and_then(|f| std::fs::read_dir(f).ok()) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.') && n != "desktop.ini")
        .collect();
    names.sort();
    names
}

/// Only names that are in the folder, never a path from the settings file.
pub fn resolve(name: &str) -> Option<PathBuf> {
    shortcuts().iter().any(|n| n == name).then(|| folder().map(|f| f.join(name))).flatten()
}
