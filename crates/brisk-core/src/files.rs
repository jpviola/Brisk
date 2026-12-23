//! Files written for the user (to Downloads): never overwrite an existing file.

use std::path::{Path, PathBuf};

/// `dir/file_name`, or, if that exists, `dir/<stem> (2).<ext>`, `(3)` and so on.
pub fn unique_path(dir: &Path, file_name: &str) -> PathBuf {
    let first = dir.join(file_name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match file_name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, format!(".{ext}")),
        _ => (file_name, String::new()),
    };
    (2u32..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .expect("a free name")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_path_adds_counter() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(unique_path(dir.path(), "a.md"), dir.path().join("a.md"));
        std::fs::write(dir.path().join("a.md"), "").unwrap();
        assert_eq!(unique_path(dir.path(), "a.md"), dir.path().join("a (2).md"));
        std::fs::write(dir.path().join("a (2).md"), "").unwrap();
        assert_eq!(unique_path(dir.path(), "a.md"), dir.path().join("a (3).md"));
        std::fs::write(dir.path().join("notes"), "").unwrap();
        assert_eq!(unique_path(dir.path(), "notes"), dir.path().join("notes (2)"), "no extension");
        std::fs::write(dir.path().join("Brisk notes 2026-12-22.md"), "").unwrap();
        assert_eq!(unique_path(dir.path(), "Brisk notes 2026-12-22.md"), dir.path().join("Brisk notes 2026-12-22 (2).md"));
    }
}
