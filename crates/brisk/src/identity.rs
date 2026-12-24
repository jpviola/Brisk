//! Brisk's identity in Windows, which reminder toasts need (docs/cef-notes.md section 3):
//! an AppUserModelID, a Start menu shortcut carrying it, and the `brisk-app:` protocol
//! that a toast click launches. Written only when missing or different: rewriting the
//! shortcut just before a toast fires drops that toast.

use std::path::{Path, PathBuf};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellLinkW, SetCurrentProcessExplicitAppUserModelID, ShellLink};

pub const APP_ID: &str = "Brisk.Browser";
/// The URL scheme toasts launch Brisk with (see `brisk_core::activation`).
pub const PROTOCOL: &str = "brisk-app";

/// Gives this process Brisk's AppUserModelID. Call before the first window exists.
pub fn set_app_id() {
    // SAFETY: a plain Win32 call with a valid string.
    if let Err(e) = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_ID)) } {
        crate::log(&format!("identity: can't set the app id: {e}"));
    }
}

/// The protocol's open command: Brisk with the link as its one argument.
pub fn open_command(exe: &Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}

/// Writes the shortcut and the registry entries that are missing or point elsewhere
/// (a moved bundle). Runs on a thread with COM initialized; failures are logged.
pub fn ensure_identity(exe: &Path) {
    // An installed copy has the installer's all-users Start menu entry; one is enough.
    let installed = exe.parent().is_some_and(crate::portable::installed);
    match if installed { Ok(false) } else { ensure_shortcut(exe) } {
        Ok(true) => crate::log("identity: Start menu shortcut written"),
        Ok(false) => {}
        Err(e) => crate::log(&format!("identity: shortcut failed: {e}")),
    }
    let base = format!("Software\\Classes\\{PROTOCOL}");
    let entries = [
        (format!("Software\\Classes\\AppUserModelId\\{APP_ID}"), "DisplayName", "Brisk".to_string()),
        (base.clone(), "", "URL:Brisk reminder".to_string()),
        (base.clone(), "URL Protocol", String::new()),
        (format!("{base}\\shell\\open\\command"), "", open_command(exe)),
    ];
    for (key, name, value) in entries {
        if read_reg(&key, name).as_deref() == Some(value.as_str()) {
            continue;
        }
        if let Err(e) = write_reg(&key, name, &value) {
            crate::log(&format!("identity: can't write HKCU\\{key} {name:?}: {e}"));
        }
    }
}

fn shortcut_path() -> Option<PathBuf> {
    // dirs::data_dir() is %APPDATA% (Roaming).
    dirs::data_dir().map(|d| d.join("Microsoft\\Windows\\Start Menu\\Programs\\Brisk.lnk"))
}

fn same_path(a: &str, b: &Path) -> bool {
    a.eq_ignore_ascii_case(&b.to_string_lossy())
}

/// Returns whether the shortcut was (re)written.
fn ensure_shortcut(exe: &Path) -> windows::core::Result<bool> {
    let Some(lnk) = shortcut_path() else { return Ok(false) };
    if lnk.exists() && shortcut_target(&lnk).is_ok_and(|t| same_path(&t, exe)) {
        return Ok(false);
    }
    write_shortcut(&lnk, exe)?;
    Ok(true)
}

/// Writes (or replaces) "Brisk" on the desktop. Runs on a thread with COM initialized.
pub fn add_desktop_shortcut(exe: &Path) {
    // dirs::desktop_dir() asks Windows for the Desktop folder, so a OneDrive-moved desktop works.
    let Some(lnk) = dirs::desktop_dir().map(|d| d.join("Brisk.lnk")) else {
        return crate::log("desktop shortcut: no Desktop folder");
    };
    match write_shortcut(&lnk, exe) {
        Ok(()) => crate::log(&format!("desktop shortcut written: {}", lnk.display())),
        Err(e) => crate::log(&format!("desktop shortcut failed: {e}")),
    }
}

/// A shortcut to `exe` with Brisk's icon and AppUserModelID (so it groups with the window).
fn write_shortcut(lnk: &Path, exe: &Path) -> windows::core::Result<()> {
    // SAFETY: COM calls on a thread that initialized COM; every pointer comes from the API.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if let Some(dir) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
        }
        link.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0)?;
        link.SetDescription(&HSTRING::from(crate::l10n_runtime::t("rust-shortcut-description", &[])))?;
        let store: IPropertyStore = link.cast()?;
        store.SetValue(&PKEY_AppUserModel_ID, &PROPVARIANT::from(APP_ID))?;
        store.Commit()?;
        link.cast::<IPersistFile>()?.Save(&HSTRING::from(lnk.as_os_str()), true)?;
    }
    Ok(())
}

fn shortcut_target(lnk: &Path) -> windows::core::Result<String> {
    // SAFETY: as in ensure_shortcut; the buffer outlives the call.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.cast::<IPersistFile>()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ)?;
        let mut buf = [0u16; 1024];
        link.GetPath(&mut buf, std::ptr::null_mut(), 0)?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Ok(String::from_utf16_lossy(&buf[..len]))
    }
}

#[cfg(test)]
fn shortcut_icon(lnk: &Path) -> windows::core::Result<String> {
    // SAFETY: as in shortcut_target.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.cast::<IPersistFile>()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ)?;
        let mut buf = [0u16; 1024];
        let mut index = 0;
        link.GetIconLocation(&mut buf, &mut index)?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Ok(String::from_utf16_lossy(&buf[..len]))
    }
}

/// A string value under HKEY_CURRENT_USER; `name` "" is the key's default value.
fn read_reg(key: &str, name: &str) -> Option<String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut size = 0u32;
    // SAFETY: the first call only asks for the size; the second gets a buffer of that size.
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_SZ, None, None, Some(&mut size)) != ERROR_SUCCESS {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2).max(1)];
        if RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) != ERROR_SUCCESS {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

fn write_reg(key: &str, name: &str, value: &str) -> windows::core::Result<()> {
    let key = HSTRING::from(key);
    let name = HSTRING::from(name);
    let data: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the key handle is closed before returning; `data` outlives the call.
    unsafe {
        let mut hkey = HKEY::default();
        RegCreateKeyExW(HKEY_CURRENT_USER, &key, None, None, REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut hkey, None).ok()?;
        let bytes = std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 2);
        let result = RegSetValueExW(hkey, PCWSTR(name.as_ptr()), None, REG_SZ, Some(bytes)).ok();
        let _ = RegCloseKey(hkey);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_command_quotes_exe_and_link() {
        assert_eq!(open_command(Path::new(r"C:\Program Files\Brisk\brisk.exe")), r#""C:\Program Files\Brisk\brisk.exe" "%1""#);
    }

    #[test]
    fn shortcut_target_compares_without_case() {
        assert!(same_path(r"c:\brisk\BRISK.EXE", Path::new(r"C:\Brisk\brisk.exe")));
        assert!(!same_path(r"C:\Old\brisk.exe", Path::new(r"C:\Brisk\brisk.exe")));
    }

    #[test]
    fn writes_a_shortcut_with_target_and_icon() {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        // SAFETY: COM for this test thread only.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let dir = std::env::temp_dir().join(format!("brisk-test-lnk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("brisk.exe");
        std::fs::write(&exe, b"").unwrap();
        let lnk = dir.join("Brisk.lnk");
        write_shortcut(&lnk, &exe).unwrap();
        assert!(same_path(&shortcut_target(&lnk).unwrap(), &exe));
        assert!(same_path(&shortcut_icon(&lnk).unwrap(), &exe), "the icon comes from brisk.exe");
    }
}
