//! The portable copy: a separate build (the `portable` feature) that keeps its data beside
//! brisk.exe when a `portable` file is there. The installed build ignores that file.

use std::path::{Path, PathBuf};

use crate::updater::PORTABLE_BUILD;

/// The marker file beside brisk.exe.
const MARKER: &str = "portable";
/// Inno Setup's uninstaller: present only in an installed copy.
#[cfg_attr(not(windows), allow(dead_code))]
const UNINSTALLER: &str = "unins000.exe";

/// `exe_dir\Data` for a portable build with the marker beside it; otherwise `local`.
pub fn choose_data_dir(exe_dir: &Path, portable_build: bool, local: PathBuf) -> PathBuf {
    if portable_build && exe_dir.join(MARKER).is_file() {
        exe_dir.join("Data")
    } else {
        local
    }
}

/// The folder brisk.exe runs from.
pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// A portable build running with its marker.
pub fn is_portable() -> bool {
    PORTABLE_BUILD && exe_dir().is_some_and(|d| d.join(MARKER).is_file())
}

/// The first-run page; a portable copy's says what it is for.
pub fn setup_url() -> &'static str {
    if is_portable() {
        "brisk://setup/?portable=1"
    } else {
        crate::controller::SETUP_URL
    }
}

/// Installed by the installer (it made the all-users Start menu entry).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn installed(exe_dir: &Path) -> bool {
    exe_dir.join(UNINSTALLER).is_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn local() -> PathBuf {
        PathBuf::from(r"C:\Users\x\AppData\Local\Brisk")
    }

    #[test]
    fn portable_build_with_marker_uses_data_beside_exe() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("portable"), b"").unwrap();
        assert_eq!(choose_data_dir(dir.path(), true, local()), dir.path().join("Data"));
    }

    #[test]
    fn portable_build_without_marker_uses_local() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(choose_data_dir(dir.path(), true, local()), local());
    }

    #[test]
    fn installed_build_ignores_the_marker() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("portable"), b"").unwrap();
        assert_eq!(choose_data_dir(dir.path(), false, local()), local());
    }

    #[test]
    fn a_marker_folder_is_not_a_marker() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("portable")).unwrap();
        assert_eq!(choose_data_dir(dir.path(), true, local()), local());
    }

    #[test]
    fn uninstaller_beside_exe_means_installed() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!installed(dir.path()));
        std::fs::write(dir.path().join("unins000.exe"), b"").unwrap();
        assert!(installed(dir.path()));
    }

    #[test]
    fn this_build_is_not_portable() {
        // Tests run without the `portable` feature, like the installed build.
        assert!(!is_portable());
        assert_eq!(setup_url(), crate::controller::SETUP_URL);
    }
}
