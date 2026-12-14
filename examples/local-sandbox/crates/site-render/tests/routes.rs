//! Route smoke tests: every public page renders with its landmarks, unknown paths answer 404,
//! the chat works without JavaScript, values are escaped and the sitemap lists every page.

use site_render::{Assets, canonical_redirect, page_paths, render};

const A: Assets = Assets::DEV;

#[test]
fn every_public_page_renders_with_layout_and_navigation() {
    for path in page_paths() {
        let p = render(&path, None, &A);
        assert_eq!(p.status, 200, "{path}");
        assert!(p.html.starts_with("<!DOCTYPE html>"), "{path}");
        assert!(
            p.html.contains("<main id=\"main\""),
            "{path}: main landmark"
        );
        assert!(p.html.contains("href=\"#main\""), "{path}: skip link");
        assert!(
            p.html.contains("href=\"/assets/site.css\""),
            "{path}: stylesheet"
        );
        for href in [
            "\"/services\"",
            "\"/technologies\"",
            "\"/cv\"",
            "\"/contact\"",
        ] {
            assert!(
                p.html.contains(&format!("href={href}")),
                "{path}: nav link {href}"
            );
        }
        assert!(
            !p.html.contains(" style=\""),
            "{path}: no inline style attributes (CSP)"
        );
        assert!(
            !p.html.contains(" onclick="),
            "{path}: no inline handlers (CSP)"
        );
    }
}

#[test]
fn home_carries_every_advertised_section_anchor() {
    let p = render("/", None, &A);
    for id in ["skills", "experience", "catalog", "testimonials"] {
        assert!(p.html.contains(&format!("id=\"{id}\"")), "missing #{id}");
    }
    assert!(p.html.contains("Zygfryd Niewiadomski-Nieśmiałek"));
    assert!(p.html.contains("application/ld+json"));
}

#[test]
fn active_nav_link_is_marked() {
    let p = render("/cv", None, &A);
    assert!(p.html.contains("href=\"/cv\" aria-current=\"page\""));
}

#[test]
fn unknown_paths_answer_404() {
    for path in ["/nope", "/services/nope", "/a/b/c"] {
        let p = render(path, None, &A);
        assert_eq!(p.status, 404, "{path}");
        assert!(p.html.contains("This page wandered off"));
    }
}

#[test]
fn chat_answers_without_javascript() {
    let p = render("/contact", Some("what are his skills?"), &A);
    assert!(p.html.contains("action=\"/contact#chat\""));
    assert!(p.html.contains("what are his skills?"));
    assert!(p.html.contains("His strongest skills are TypeScript"));
    let d = render("/services/web-frontends", Some("services"), &A);
    assert!(d.html.contains("action=\"/services/web-frontends#chat\""));
    assert!(d.html.contains("He offers friendly SI chatbot embedding"));
}

#[test]
fn chat_question_is_escaped_and_capped() {
    let p = render("/contact", Some("<script>alert(1)</script>"), &A);
    assert!(!p.html.contains("<script>alert(1)"));
    assert!(p.html.contains("&#60;script&#62;") || p.html.contains("&lt;script&gt;"));
    let long = "x".repeat(500);
    let p = render("/contact", Some(&long), &A);
    assert!(p.html.contains(&"x".repeat(200)));
    assert!(!p.html.contains(&"x".repeat(201)));
}

#[test]
fn doc_page_renders_blocks_and_related_links() {
    let p = render("/services/si-chatbot-embedding", None, &A);
    assert!(p.html.contains("class=\"callout callout--si\""));
    assert!(p.html.contains("class=\"checklist\""));
    assert!(p.html.contains("href=\"/services/fullstack-consulting\""));
}

#[test]
fn canonicalisation_lowercases_and_strips_trailing_slashes() {
    assert_eq!(canonical_redirect("/"), None);
    assert_eq!(canonical_redirect("/cv"), None);
    assert_eq!(canonical_redirect("/CV"), Some("/cv".to_owned()));
    assert_eq!(
        canonical_redirect("/services/"),
        Some("/services".to_owned())
    );
    assert_eq!(canonical_redirect("//"), Some("/".to_owned()));
}

#[test]
fn sitemap_and_llms_list_every_page() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../public");
    let sitemap = std::fs::read_to_string(format!("{root}/sitemap.xml")).expect("sitemap.xml");
    let llms = std::fs::read_to_string(format!("{root}/llms.txt")).expect("llms.txt");
    for path in page_paths() {
        let loc = format!("<loc>https://demo.invalid{path}</loc>");
        assert!(sitemap.contains(&loc), "sitemap misses {path}");
        assert!(llms.contains(&path), "llms.txt misses {path}");
    }
}
