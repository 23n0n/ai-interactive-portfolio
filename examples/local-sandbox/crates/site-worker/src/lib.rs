//! The sandbox Worker. Static files (`/assets/*`, `/fonts/*`, the three text files) are served by
//! the asset layer and never reach this code (`run_worker_first` in wrangler.jsonc). Every other
//! request is a page: canonicalise (301), allow GET/HEAD only, render, add security headers.

pub mod headers;

mod asset_paths {
    #![allow(dead_code)]
    include!(concat!(env!("OUT_DIR"), "/asset_paths.rs"));
}

use site_render::Assets;
use worker::{Context, Env, Method, Request, Response, Result, event};

/// Asset URLs compiled in from `dist/asset-paths.rs` (or the development defaults).
pub const ASSETS: Assets = Assets {
    site_css: asset_paths::SITE_CSS,
    motion_js: asset_paths::MOTION_JS,
    chat_js: asset_paths::CHAT_JS,
};

/// Adds the security headers and `extra` to the response's own headers. `Response::with_headers`
/// would replace the set and drop `content-type` / `location`, so the existing set is extended.
fn with_headers(mut resp: Response, extra: &[(&str, &str)]) -> Result<Response> {
    let h = resp.headers_mut();
    for (k, v) in headers::SECURITY_HEADERS.iter().chain(extra) {
        h.set(k, v)?;
    }
    Ok(resp)
}

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    let mut url = req.url()?;

    if !matches!(req.method(), Method::Get | Method::Head) {
        let r = Response::error("Method Not Allowed", 405)?;
        return with_headers(r, &[("allow", "GET, HEAD"), ("cache-control", "no-store")]);
    }

    if let Some(target) = site_render::canonical_redirect(url.path()) {
        url.set_path(&target);
        // Not `Response::redirect_with_status`: the runtime makes the headers of a
        // `Response.redirect()` immutable, so adding the security headers would fail.
        let r = Response::builder()
            .with_status(301)
            .with_header("location", url.as_str())?
            .empty();
        return with_headers(r, &[]);
    }

    let question = url
        .query_pairs()
        .find(|(k, _)| k == "q")
        .map(|(_, v)| v.into_owned());
    let page = site_render::render(url.path(), question.as_deref(), &ASSETS);
    let cache = headers::cache_control(question.is_some());
    let r = Response::from_html(page.html)?.with_status(page.status);
    with_headers(r, &[("cache-control", cache)])
}
