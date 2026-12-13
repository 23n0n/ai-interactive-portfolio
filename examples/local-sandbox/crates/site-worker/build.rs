//! Compiles in the hashed asset URLs that `cargo run -p xtask -- build` writes to
//! `dist/asset-paths.rs`. Without that file (tests on a fresh tree) a stub keeps the development
//! defaults of `site_render::Assets::DEV`.
use std::{env, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let src = manifest.join("../../dist/asset-paths.rs");
    println!("cargo::rerun-if-changed={}", src.display());
    println!("cargo::rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("asset_paths.rs");
    let body = match fs::read_to_string(&src) {
        Ok(s) => format!("{s}\npub const PRESENT: bool = true;\n"),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            panic!("read {}: {e}", src.display())
        }
        Err(_) => concat!(
            "pub const PRESENT: bool = false;\n",
            "pub const SITE_CSS: &str = \"/assets/site.css\";\n",
            "pub const MOTION_JS: &str = \"/assets/motion.js\";\n",
            "pub const CHAT_JS: &str = \"/assets/chat.js\";\n",
        )
        .to_owned(),
    };
    fs::write(out, body).expect("write asset_paths.rs");
}
