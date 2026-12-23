use std::path::Path;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dist = Path::new(&manifest).join("../../ui/dist");
    println!("cargo:rerun-if-changed=../../ui/dist");
    if !dist.join("topbar/index.html").exists() {
        panic!("ui/dist not found: run `npm run build` in ui/ first");
    }
}
