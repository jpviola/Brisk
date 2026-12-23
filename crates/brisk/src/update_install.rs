//! Downloading, verifying and starting the update installer.
//!
//! The installer goes into a folder made fresh for it under the user's temp folder, is written
//! up to the size the signed manifest promises and no further, then is hashed and started
//! through a handle that lets nobody else write to or delete it while it runs. Brisk waits for
//! the installer: a successful install closes Brisk first (the installer's Restart Manager);
//! an installer that exits while Brisk still runs installed nothing.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use brisk_core::update::{sha256_hex, Asset, RELEASES_PREFIX};

/// Other processes may read the file (Windows' loader does) but not write or delete it.
const FILE_SHARE_READ: u32 = 1;
/// Inno Setup: no questions, Brisk's own window closed by the installer if still open.
const INSTALLER_ARGS: &str = "/SILENT /SP- /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS";

#[derive(Debug)]
pub enum InstallError {
    Network(String),
    Size,
    Hash,
    Io(std::io::Error),
    /// The installer exited while Brisk was still running (a declined administrator prompt,
    /// or an error): nothing was installed. Carries its exit code.
    NotInstalled(u32),
}

impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstallError::Network(e) => write!(f, "network: {e}"),
            InstallError::Size => f.write_str("the size doesn't match the manifest"),
            InstallError::Hash => f.write_str("the SHA-256 doesn't match the manifest"),
            InstallError::Io(e) => write!(f, "{e}"),
            InstallError::NotInstalled(code) => write!(f, "the installer exited (code {code}) without installing"),
        }
    }
}

impl From<std::io::Error> for InstallError {
    fn from(e: std::io::Error) -> Self {
        InstallError::Io(e)
    }
}

/// Belt and braces: the manifest check already requires this.
pub fn download_url_allowed(url: &str) -> bool {
    url.starts_with(RELEASES_PREFIX)
}

/// A new, empty folder under `base` that didn't exist before this call.
pub fn fresh_dir(base: &Path) -> std::io::Result<PathBuf> {
    let stem = format!("brisk-update-{}-{}", std::process::id(), crate::controller::now_ms());
    for n in 0..100 {
        let name = if n == 0 { stem.clone() } else { format!("{stem}-{n}") };
        match create_named(base, &name) {
            Ok(dir) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "no free update folder name"))
}

/// `create_dir`, which fails if the folder exists: an existing folder is never reused.
fn create_named(base: &Path, name: &str) -> std::io::Result<PathBuf> {
    let dir = base.join(name);
    std::fs::create_dir(&dir)?;
    Ok(dir)
}

/// Writes exactly `size` bytes of `body` to `dest`. A shorter or longer body is refused
/// and `dest` deleted. `progress` gets each new whole percent.
pub fn save_capped(body: &mut impl Read, dest: &Path, size: u64, mut progress: impl FnMut(u8)) -> Result<(), InstallError> {
    let result = (|| -> Result<(), InstallError> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(dest)?;
        let mut buf = vec![0u8; 64 * 1024];
        let mut total: u64 = 0;
        let mut last: u8 = 0;
        loop {
            let n = body.read(&mut buf).map_err(|e| InstallError::Network(e.to_string()))?;
            if n == 0 {
                break;
            }
            if total + n as u64 > size {
                return Err(InstallError::Size);
            }
            file.write_all(&buf[..n])?;
            total += n as u64;
            let percent = (total * 100).checked_div(size).unwrap_or(100) as u8;
            if percent > last {
                last = percent;
                progress(percent);
            }
        }
        if total != size {
            return Err(InstallError::Size);
        }
        file.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    result
}

/// Opens the installer so no one else can change it, then checks its size and SHA-256
/// through that same handle. On a mismatch the file and its folder are deleted. Keep the
/// returned handle open until the installer has started.
pub fn verify_and_hold(path: &Path, asset: &Asset) -> Result<File, InstallError> {
    let checked = (|| -> Result<File, InstallError> {
        let file = OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path)?;
        if file.metadata()?.len() != asset.size {
            return Err(InstallError::Size);
        }
        if !sha256_hex(&mut &file)?.eq_ignore_ascii_case(&asset.sha256) {
            return Err(InstallError::Hash);
        }
        Ok(file)
    })();
    if checked.is_err() {
        discard(path);
    }
    checked
}

/// Deletes the downloaded file and its folder.
pub fn discard(path: &Path) {
    let _ = std::fs::remove_file(path);
    if let Some(dir) = path.parent() {
        let _ = std::fs::remove_dir(dir);
    }
}

/// Runs the installer with `launch`, which returns its exit code once it has finished, while
/// `held` keeps the file locked. A successful install closes Brisk (Restart Manager) before the
/// installer exits, so if `launch` returns at all, nothing was installed: the file and its
/// folder are deleted and the result is an error.
pub fn run_and_wait(path: &Path, held: File, launch: impl FnOnce(&Path) -> std::io::Result<u32>) -> Result<(), InstallError> {
    let outcome = launch(path);
    drop(held);
    discard(path);
    match outcome {
        Ok(code) => Err(InstallError::NotInstalled(code)),
        Err(e) => Err(InstallError::Io(e)),
    }
}

/// Starts the installer and waits for it to exit; returns its exit code.
///
/// Inno Setup's loader starts without administrator rights and asks for them (UAC) part way
/// through, so a declined prompt shows up here as the process exiting early.
pub fn launch_installer(path: &Path) -> std::io::Result<u32> {
    use windows::core::{w, HSTRING};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
    // ShellExecuteEx wants COM on the calling thread; an "already initialised" result is fine.
    // SAFETY: no pointers are passed.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let file = HSTRING::from(path.as_os_str());
    let params = HSTRING::from(INSTALLER_ARGS);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("open"),
        lpFile: windows::core::PCWSTR(file.as_ptr()),
        lpParameters: windows::core::PCWSTR(params.as_ptr()),
        nShow: 1, // SW_SHOWNORMAL
        ..Default::default()
    };
    // SAFETY: `info` and the strings it points to live until the call returns.
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| std::io::Error::other(e.to_string()))?;
    let process = info.hProcess;
    if process.is_invalid() {
        return Err(std::io::Error::other("the installer started without a process handle"));
    }
    let mut code = 0u32;
    // SAFETY: `process` is the handle ShellExecuteExW returned; it is closed once, here.
    let got = unsafe {
        WaitForSingleObject(process, INFINITE);
        let got = GetExitCodeProcess(process, &mut code);
        let _ = CloseHandle(process);
        got
    };
    got.map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(code)
}


#[cfg(test)]
mod tests {
    use super::*;
    use brisk_core::update::Asset;
    use std::io::Read;

    const ABC_SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    /// Yields one byte per read, like a slow network.
    struct Trickle(Vec<u8>, usize);
    impl Read for Trickle {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.1 >= self.0.len() || buf.is_empty() {
                return Ok(0);
            }
            buf[0] = self.0[self.1];
            self.1 += 1;
            Ok(1)
        }
    }

    fn asset(size: u64, sha256: &str) -> Asset {
        Asset { url: "https://github.com/jpviola/Brisk/releases/download/v0.2.0/x.exe".into(), size, sha256: sha256.into() }
    }

    #[test]
    fn short_download_is_not_run() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("setup.exe");
        let r = save_capped(&mut &[1u8; 10][..], &dest, 20, |_| {});
        assert!(matches!(r, Err(InstallError::Size)), "{r:?}");
        assert!(!dest.exists());
    }

    #[test]
    fn oversized_download_stops_at_the_promised_size() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("setup.exe");
        let r = save_capped(&mut &[1u8; 30][..], &dest, 20, |_| {});
        assert!(matches!(r, Err(InstallError::Size)), "{r:?}");
        assert!(!dest.exists());
    }

    #[test]
    fn exact_download_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("setup.exe");
        save_capped(&mut &b"abc"[..], &dest, 3, |_| {}).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"abc");
    }

    #[test]
    fn progress_reports_whole_percents_once() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("setup.exe");
        let mut seen = Vec::new();
        save_capped(&mut Trickle(vec![7u8; 200], 0), &dest, 200, |p| seen.push(p)).unwrap();
        assert!(seen.windows(2).all(|w| w[0] < w[1]), "{seen:?}");
        assert_eq!(seen.last(), Some(&100));
        assert_eq!(seen.len(), 100);
    }

    #[test]
    fn hash_mismatch_deletes_the_file() {
        let base = tempfile::tempdir().unwrap();
        let dir = fresh_dir(base.path()).unwrap();
        let path = dir.join("setup.exe");
        std::fs::write(&path, b"abc").unwrap();
        let r = verify_and_hold(&path, &asset(3, &"0".repeat(64)));
        assert!(matches!(r, Err(InstallError::Hash)), "{r:?}");
        assert!(!path.exists());
        assert!(!dir.exists());
    }

    #[test]
    fn size_mismatch_deletes_the_file() {
        let base = tempfile::tempdir().unwrap();
        let dir = fresh_dir(base.path()).unwrap();
        let path = dir.join("setup.exe");
        std::fs::write(&path, b"abc").unwrap();
        let r = verify_and_hold(&path, &asset(4, ABC_SHA));
        assert!(matches!(r, Err(InstallError::Size)), "{r:?}");
        assert!(!path.exists());
    }

    #[test]
    fn held_installer_refuses_writers() {
        let base = tempfile::tempdir().unwrap();
        let dir = fresh_dir(base.path()).unwrap();
        let path = dir.join("setup.exe");
        std::fs::write(&path, b"abc").unwrap();
        let held = verify_and_hold(&path, &asset(3, ABC_SHA)).unwrap();
        assert!(std::fs::OpenOptions::new().write(true).open(&path).is_err());
        assert!(std::fs::remove_file(&path).is_err());
        drop(held);
        assert!(std::fs::OpenOptions::new().write(true).open(&path).is_ok());
    }

    #[test]
    fn installer_exit_while_brisk_runs_means_not_installed() {
        // Inno's loader asks for an administrator only after it starts: a declined prompt makes
        // it exit while Brisk is still running. The file stays locked the whole time it runs.
        let base = tempfile::tempdir().unwrap();
        let dir = fresh_dir(base.path()).unwrap();
        let path = dir.join("setup.exe");
        std::fs::write(&path, b"abc").unwrap();
        let held = verify_and_hold(&path, &asset(3, ABC_SHA)).unwrap();
        let mut locked_while_running = false;
        let r = run_and_wait(&path, held, |p| {
            locked_while_running = std::fs::OpenOptions::new().write(true).open(p).is_err();
            Ok(1223) // ERROR_CANCELLED
        });
        assert!(locked_while_running);
        assert!(matches!(r, Err(InstallError::NotInstalled(1223))), "{r:?}");
        assert!(!path.exists());
        assert!(!dir.exists());
    }

    #[test]
    fn installer_that_fails_to_start_leaves_no_file() {
        let base = tempfile::tempdir().unwrap();
        let dir = fresh_dir(base.path()).unwrap();
        let path = dir.join("setup.exe");
        std::fs::write(&path, b"abc").unwrap();
        let held = verify_and_hold(&path, &asset(3, ABC_SHA)).unwrap();
        let r = run_and_wait(&path, held, |_| Err(std::io::Error::other("no")));
        assert!(matches!(r, Err(InstallError::Io(_))), "{r:?}");
        assert!(!path.exists());
    }

    #[test]
    fn fresh_dir_never_reuses() {
        let base = tempfile::tempdir().unwrap();
        let a = fresh_dir(base.path()).unwrap();
        let b = fresh_dir(base.path()).unwrap();
        assert_ne!(a, b);
        assert!(a.is_dir() && b.is_dir());
        assert!(create_named(base.path(), a.file_name().unwrap().to_str().unwrap()).is_err());
    }

    #[test]
    fn only_release_urls_are_downloaded() {
        assert!(download_url_allowed("https://github.com/jpviola/Brisk/releases/download/v0.2.0/x.exe"));
        assert!(!download_url_allowed("https://github.com.evil.example/jpviola/Brisk/releases/download/x.exe"));
    }
}
