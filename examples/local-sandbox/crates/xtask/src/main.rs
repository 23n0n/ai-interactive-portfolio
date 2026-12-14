//! Host-only build tooling. `cargo run -p xtask -- build`:
//!   1. replaces `dist/site` with a copy of `public/` (fonts, llms.txt, robots.txt, sitemap.xml);
//!   2. concatenates `styles/` in [`CSS_ORDER`], strips comments and blank lines, and writes
//!      `dist/site/assets/site.<hash>.css`;
//!   3. writes each island as `dist/site/assets/<name>.<hash>.js` (comment lines stripped);
//!   4. writes `dist/asset-paths.rs`, which `crates/site-worker/build.rs` compiles in.
//!
//! Every path is resolved from this crate's manifest directory, never from the working directory.

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use sha2::{Digest, Sha256};

/// Stylesheets in cascade order. A file under `styles/` that is missing here fails the build.
const CSS_ORDER: &[&str] = &[
    "tokens.css",
    "public/fonts.css",
    "public/base.css",
    "public/layout.css",
    "public/components.css",
    "public/chat.css",
    "public/motion.css",
    "public/print.css",
];

/// Islands: `islands/<name>/<name>.js`.
const ISLANDS: &[&str] = &["motion", "chat"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "build" => match build(&workspace_root()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("xtask build failed: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo run -p xtask -- build");
            ExitCode::from(2)
        }
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

type Res<T> = Result<T, String>;

fn ctx<T>(r: std::io::Result<T>, what: &str, p: &Path) -> Res<T> {
    r.map_err(|e| format!("{what} {}: {e}", p.display()))
}

fn build(root: &Path) -> Res<()> {
    let root = ctx(root.canonicalize(), "resolve", root)?;
    // Refuse to touch anything unless this really is the sandbox workspace.
    for marker in [
        "Cargo.toml",
        "rust-toolchain.toml",
        "public",
        "styles",
        "islands",
        "templates",
    ] {
        if !root.join(marker).exists() {
            return Err(format!(
                "{} is not the workspace root (no {marker})",
                root.display()
            ));
        }
    }
    // Validate and read every input before anything on disk is removed.
    check_css_list(&root.join("styles"))?;
    let mut css = String::new();
    for rel in CSS_ORDER {
        let p = root.join("styles").join(rel);
        css.push_str(&strip_css(&ctx(fs::read_to_string(&p), "read", &p)?));
    }
    let mut islands = Vec::new();
    for name in ISLANDS {
        let p = root.join("islands").join(name).join(format!("{name}.js"));
        islands.push((*name, strip_js(&ctx(fs::read_to_string(&p), "read", &p)?)));
    }

    let dist = root.join("dist");
    if fs::symlink_metadata(&dist).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!("refusing symlinked {}", dist.display()));
    }
    let site = dist.join("site");
    if site.exists() {
        ctx(fs::remove_dir_all(&site), "remove", &site)?;
    }
    let assets = site.join("assets");
    ctx(fs::create_dir_all(&assets), "create", &assets)?;

    let copied = copy_dir(&root.join("public"), &site)?;

    let site_css = write_hashed(&assets, "site", "css", css.as_bytes())?;
    let mut island_urls = Vec::new();
    for (name, js) in &islands {
        island_urls.push(write_hashed(&assets, name, "js", js.as_bytes())?);
    }

    let paths = asset_paths_rs(&site_css, &island_urls[0], &island_urls[1]);
    let out = dist.join("asset-paths.rs");
    ctx(fs::write(&out, paths), "write", &out)?;

    println!(
        "xtask build: {copied} public files, {site_css}, {}",
        island_urls.join(", ")
    );
    println!(
        "xtask build: wrote {} and {}",
        site.display(),
        out.display()
    );
    Ok(())
}

/// Copies `from` into `to` recursively; returns the number of files copied. Symlinks are refused.
fn copy_dir(from: &Path, to: &Path) -> Res<usize> {
    let mut n = 0;
    ctx(fs::create_dir_all(to), "create", to)?;
    for entry in ctx(fs::read_dir(from), "read dir", from)? {
        let entry = ctx(entry, "read entry in", from)?;
        let src = entry.path();
        let ty = ctx(entry.file_type(), "stat", &src)?;
        let dst = to.join(entry.file_name());
        if ty.is_symlink() {
            return Err(format!("refusing symlink {}", src.display()));
        } else if ty.is_dir() {
            n += copy_dir(&src, &dst)?;
        } else {
            ctx(fs::copy(&src, &dst), "copy", &src)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Every `.css` file under `styles/` must be listed in [`CSS_ORDER`], and every entry must exist.
fn check_css_list(styles: &Path) -> Res<()> {
    let mut found = Vec::new();
    collect_css(styles, styles, &mut found)?;
    for f in &found {
        if !CSS_ORDER.contains(&f.as_str()) {
            return Err(format!("styles/{f} is not listed in CSS_ORDER"));
        }
    }
    for f in CSS_ORDER {
        if !found.iter().any(|x| x == f) {
            return Err(format!("CSS_ORDER lists missing styles/{f}"));
        }
    }
    Ok(())
}

fn collect_css(base: &Path, dir: &Path, out: &mut Vec<String>) -> Res<()> {
    for entry in ctx(fs::read_dir(dir), "read dir", dir)? {
        let entry = ctx(entry, "read entry in", dir)?;
        let p = entry.path();
        let ty = ctx(entry.file_type(), "stat", &p)?;
        if ty.is_symlink() {
            return Err(format!("refusing symlink {}", p.display()));
        } else if ty.is_dir() {
            collect_css(base, &p, out)?;
        } else if p.extension().is_some_and(|e| e == "css") {
            let rel = p.strip_prefix(base).map_err(|e| e.to_string())?;
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Removes `/* ... */` comments, trims lines and drops blank ones. The stylesheets never put
/// `/*` inside a string, so no CSS parser is needed.
fn strip_css(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = match rest[start + 2..].find("*/") {
            Some(end) => &rest[start + 2 + end + 2..],
            None => "",
        };
    }
    out.push_str(rest);
    out.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| format!("{l}\n"))
        .collect()
}

/// Drops whole-line `//` comments and blank lines; code lines are kept verbatim.
fn strip_js(src: &str) -> String {
    src.lines()
        .filter(|l| {
            let t = l.trim_start();
            !t.is_empty() && !t.starts_with("//")
        })
        .map(|l| format!("{l}\n"))
        .collect()
}

fn short_hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(6)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Writes `<dir>/<stem>.<hash>.<ext>` and returns its public URL `/assets/...`.
fn write_hashed(dir: &Path, stem: &str, ext: &str, bytes: &[u8]) -> Res<String> {
    let name = format!("{stem}.{}.{ext}", short_hash(bytes));
    let p = dir.join(&name);
    ctx(fs::write(&p, bytes), "write", &p)?;
    Ok(format!("/assets/{name}"))
}

fn asset_paths_rs(css: &str, motion: &str, chat: &str) -> String {
    format!(
        "// Generated by `cargo run -p xtask -- build`. Do not edit.\n\
         pub const SITE_CSS: &str = {css:?};\n\
         pub const MOTION_JS: &str = {motion:?};\n\
         pub const CHAT_JS: &str = {chat:?};\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_comments_and_blank_lines_are_stripped() {
        let s = strip_css("/* a */\n.x { color: red; } /* b\nc */\n\n  .y{content:\"✓\"}\n");
        assert_eq!(s, ".x { color: red; }\n.y{content:\"✓\"}\n");
        assert_eq!(strip_css("a /* unterminated"), "a\n");
    }

    #[test]
    fn js_comment_lines_are_stripped_and_code_kept() {
        let s = strip_js("// head\nconst u = \"https://x\"; // tail\n\n  // indented\nf();\n");
        assert_eq!(s, "const u = \"https://x\"; // tail\nf();\n");
    }

    #[test]
    fn hash_is_stable_and_content_addressed() {
        assert_eq!(short_hash(b"a"), short_hash(b"a"));
        assert_ne!(short_hash(b"a"), short_hash(b"b"));
        assert_eq!(short_hash(b"a").len(), 12);
    }

    #[test]
    fn styles_dir_matches_css_order() {
        check_css_list(&workspace_root().join("styles")).expect("CSS_ORDER in sync");
    }

    #[test]
    fn every_island_exists() {
        for name in ISLANDS {
            let p = workspace_root()
                .join("islands")
                .join(name)
                .join(format!("{name}.js"));
            assert!(p.is_file(), "{}", p.display());
        }
    }

    #[test]
    fn asset_paths_file_defines_the_worker_constants() {
        let s = asset_paths_rs(
            "/assets/site.1.css",
            "/assets/motion.2.js",
            "/assets/chat.3.js",
        );
        for c in ["SITE_CSS", "MOTION_JS", "CHAT_JS"] {
            assert!(s.contains(&format!("pub const {c}: &str")));
        }
    }
}
