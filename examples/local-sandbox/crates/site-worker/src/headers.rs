//! Response headers for every Worker answer. Pure data, tested on the host.

/// Strict CSP: nothing inline is allowed. Islands load from `'self'`; the JSON-LD block is a data
/// block, not script, so it needs no hash. `form-action 'self'` covers the chat form.
pub const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; \
font-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

pub const SECURITY_HEADERS: &[(&str, &str)] = &[
    ("content-security-policy", CSP),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
    ("x-frame-options", "DENY"),
    ("cross-origin-opener-policy", "same-origin"),
    (
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=()",
    ),
    (
        "strict-transport-security",
        "max-age=31536000; includeSubDomains",
    ),
];

/// Pages revalidate on every visit; a page that echoes a chat question is never stored.
pub fn cache_control(has_question: bool) -> &'static str {
    if has_question { "no-store" } else { "no-cache" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csp_is_strict() {
        assert!(CSP.starts_with("default-src 'none'"));
        assert!(!CSP.contains("unsafe-inline"));
        assert!(!CSP.contains("unsafe-eval"));
        assert!(CSP.contains("frame-ancestors 'none'"));
    }

    #[test]
    fn security_headers_are_unique_and_lowercase() {
        let mut names: Vec<_> = SECURITY_HEADERS.iter().map(|(k, _)| *k).collect();
        assert!(
            names
                .iter()
                .all(|n| n.chars().all(|c| !c.is_ascii_uppercase()))
        );
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), SECURITY_HEADERS.len());
    }

    #[test]
    fn chat_answers_are_not_cached() {
        assert_eq!(cache_control(true), "no-store");
        assert_eq!(cache_control(false), "no-cache");
    }

    #[test]
    fn rendered_pages_need_nothing_the_csp_forbids() {
        for path in site_render::page_paths() {
            let html = site_render::render(&path, None, &crate::ASSETS).html;
            assert!(
                !html.contains("<style"),
                "{path}: inline <style> is blocked by the CSP"
            );
            assert!(
                !html.contains("<script>"),
                "{path}: inline script is blocked by the CSP"
            );
            assert!(
                !html.contains("src=\"http"),
                "{path}: third-party script or image"
            );
        }
    }
}
