// rust-embed needs panel/dist to exist at compile time. If the panel has not
// been built yet, drop in a placeholder page that says so.
use std::path::Path;

fn main() {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../panel/dist");
    println!("cargo:rerun-if-changed={}", dist.display());
    if !dist.join("index.html").exists() {
        std::fs::create_dir_all(&dist).expect("create panel/dist");
        std::fs::write(
            dist.join("index.html"),
            "<!doctype html><title>Phosphor VFD</title><p>Panel not built. Run <code>npm run build</code> in <code>panel/</code>.</p>",
        )
        .expect("write placeholder");
    }
}
