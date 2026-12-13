//! Route table and server-side rendering. Pure functions: a path (and the optional chat question)
//! goes in, a status and an HTML document come out, so every page is testable on the host without
//! the Workers runtime. Pages work without JavaScript; islands only enhance them.

mod pages;

pub use pages::{NAV, NavLink};

/// URLs of the built assets. The worker passes the hashed URLs that `xtask build` wrote to
/// `dist/asset-paths.rs`; tests and fresh trees use [`Assets::DEV`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assets {
    pub site_css: &'static str,
    pub motion_js: &'static str,
    pub chat_js: &'static str,
}

impl Assets {
    pub const DEV: Assets = Assets {
        site_css: "/assets/site.css",
        motion_js: "/assets/motion.js",
        chat_js: "/assets/chat.js",
    };
}

/// A rendered document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub status: u16,
    pub html: String,
}

/// Longest chat question echoed back into a page.
pub const MAX_QUESTION_CHARS: usize = 200;

/// Canonical form of a page path: lower case, no trailing slash (except `/`). Returns the target
/// when the request path is not canonical, so the worker can answer 301.
pub fn canonical_redirect(path: &str) -> Option<String> {
    let mut canon = path.to_ascii_lowercase();
    while canon.len() > 1 && canon.ends_with('/') {
        canon.pop();
    }
    if canon.is_empty() {
        canon.push('/');
    }
    (canon != path).then_some(canon)
}

/// Renders the page for `path`. `question` is the `q` query parameter of the chat form.
pub fn render(path: &str, question: Option<&str>, assets: &Assets) -> Page {
    let question = question
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| q.chars().take(MAX_QUESTION_CHARS).collect::<String>());
    let q = question.as_deref();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segments.as_slice() {
        [] => pages::home(assets),
        ["contact"] => pages::contact(q, assets),
        ["cv"] => pages::cv(assets),
        [c] => match site_model::collection(c) {
            Some(col) => pages::collection(col, assets),
            None => pages::not_found(assets),
        },
        [c, d] => match site_model::doc(c, d) {
            Some(doc) => pages::doc(doc, q, assets),
            None => pages::not_found(assets),
        },
        _ => pages::not_found(assets),
    }
}

/// Every public page path, in sitemap order (used by tests and kept equal to `public/sitemap.xml`).
pub fn page_paths() -> Vec<String> {
    let mut out = vec!["/".to_owned()];
    for c in site_model::COLLECTIONS {
        out.push(format!("/{}", c.slug));
        out.extend(c.docs.iter().map(|d| format!("/{}/{}", c.slug, d.slug)));
    }
    out.push("/contact".to_owned());
    out.push("/cv".to_owned());
    out
}
