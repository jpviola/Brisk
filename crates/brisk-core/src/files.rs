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

/// `name` as a Windows file name stem: no reserved characters or device names, no trailing
/// dots or spaces, at most 100 characters; "Drawing" if nothing is left.
pub fn safe_file_name(name: &str) -> String {
    let replaced: String = name
        .chars()
        .map(|c| if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') { '-' } else { c })
        .take(100)
        .collect();
    let trimmed = replaced.trim().trim_end_matches(['.', ' ']).trim();
    if trimmed.is_empty() {
        return "Drawing".to_string();
    }
    let upper = trimmed.to_ascii_uppercase();
    let device = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")) && upper.as_bytes()[3].is_ascii_digit());
    if device {
        format!("_{trimmed}")
    } else {
        trimmed.to_string()
    }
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

    #[test]
    fn safe_file_name_cleans_windows_names() {
        assert_eq!(safe_file_name("Map of Spain"), "Map of Spain");
        assert_eq!(safe_file_name(r#"a<b>c:d"e/f\g|h?i*j"#), "a-b-c-d-e-f-g-h-i-j");
        assert_eq!(safe_file_name("tab\there"), "tab-here");
        assert_eq!(safe_file_name("  dots... "), "dots");
        assert_eq!(safe_file_name("CON"), "_CON");
        assert_eq!(safe_file_name("lpt1"), "_lpt1");
        assert_eq!(safe_file_name("   "), "Drawing");
        assert_eq!(safe_file_name("..."), "Drawing");
        assert_eq!(safe_file_name(&"é".repeat(300)).chars().count(), 100);
    }
}
