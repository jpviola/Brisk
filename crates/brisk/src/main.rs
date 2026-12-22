// Sandboxed Windows builds are started by CEF's bootstrap.exe, which loads
// brisk.dll (see lib.rs). This binary only exists so non-sandbox builds work.
fn main() {
    #[cfg(feature = "sandbox")]
    eprintln!("Run the bundled brisk.exe (CEF bootstrap) instead.");
}
