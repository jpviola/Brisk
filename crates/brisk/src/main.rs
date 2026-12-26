// Sandboxed Windows builds are started by CEF's bootstrap.exe, which loads
// brisk.dll (see lib.rs). This binary only exists so non-sandbox builds work.
#[cfg(not(target_os = "linux"))]
fn main() {
    #[cfg(feature = "sandbox")]
    eprintln!("Run the bundled brisk.exe (CEF bootstrap) instead.");
}

// On Linux this binary is Brisk: every CEF process, and the school file tool.
#[cfg(target_os = "linux")]
fn main() {
    std::process::exit(brisk::linux_main());
}
