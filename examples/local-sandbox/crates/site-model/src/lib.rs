//! Local data module for the sandbox. Content is data, not markup: every page is rendered from
//! these typed values. A Supabase-backed reader can replace this crate's functions later without
//! touching the templates (see adr/ADR-0001-local-data-demo.md).
//!
//! Everything here is fictional placeholder content for the persona
//! "Zygfryd Niewiadomski-Nieśmiałek".

mod data;

pub use data::{COLLECTIONS, CV, EXPERIENCES, PERSON, SKILL_GROUPS, TESTIMONIALS};

/// One typed content block of a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    P(&'static str),
    H2(&'static str),
    H3(&'static str),
    List {
        ordered: bool,
        items: &'static [&'static str],
    },
    Callout {
        tone: Tone,
        title: Option<&'static str>,
        text: &'static str,
    },
    Checklist(&'static [&'static str]),
}

/// Visual tone of a callout block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Warn,
    Si,
}

impl Tone {
    /// CSS modifier used by `.callout--<tone>`.
    pub fn class(self) -> &'static str {
        match self {
            Tone::Info => "info",
            Tone::Warn => "warn",
            Tone::Si => "si",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentDoc {
    pub slug: &'static str,
    pub collection: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub intro: &'static str,
    pub tags: &'static [&'static str],
    pub related_slugs: &'static [&'static str],
    pub blocks: &'static [Block],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Collection {
    pub slug: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub docs: &'static [ContentDoc],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person {
    pub first_name: &'static str,
    pub full_name: &'static str,
    pub initials: &'static str,
    pub role: &'static str,
    pub brand: &'static str,
    pub about: &'static str,
    pub tagline: &'static str,
    pub location: &'static str,
    pub email: &'static str,
    pub github: &'static str,
    pub linkedin: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Experience {
    pub role: &'static str,
    pub company: &'static str,
    pub period: &'static str,
    pub summary: &'static str,
    pub highlights: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillGroup {
    pub label: &'static str,
    pub title: &'static str,
    pub skills: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Testimonial {
    pub name: &'static str,
    pub role: &'static str,
    pub quote: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Education {
    pub degree: &'static str,
    pub school: &'static str,
    pub period: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cv {
    pub headline: &'static str,
    pub summary: &'static str,
    pub certifications: &'static [&'static str],
    pub education: &'static [Education],
    pub notes: &'static str,
}

/// Maximum number of related links on a document page.
pub const MAX_RELATED: usize = 6;

pub fn collection(slug: &str) -> Option<&'static Collection> {
    COLLECTIONS.iter().find(|c| c.slug == slug)
}

pub fn doc(collection_slug: &str, doc_slug: &str) -> Option<&'static ContentDoc> {
    collection(collection_slug)?
        .docs
        .iter()
        .find(|d| d.slug == doc_slug)
}

fn all_docs() -> impl Iterator<Item = &'static ContentDoc> {
    COLLECTIONS.iter().flat_map(|c| c.docs.iter())
}

/// Related documents: explicit references first, then backlinks, then tag matches; never the
/// document itself, no duplicates, at most [`MAX_RELATED`].
pub fn related(doc: &ContentDoc) -> Vec<&'static ContentDoc> {
    let explicit = doc
        .related_slugs
        .iter()
        .filter_map(|s| all_docs().find(|d| d.slug == *s));
    let backlinks = all_docs().filter(|d| d.related_slugs.contains(&doc.slug));
    let tag_match = all_docs().filter(|d| d.tags.iter().any(|t| doc.tags.contains(t)));
    let mut out: Vec<&'static ContentDoc> = Vec::new();
    for d in explicit.chain(backlinks).chain(tag_match) {
        if d.slug != doc.slug && !out.iter().any(|o| o.slug == d.slug) {
            out.push(d);
        }
    }
    out.truncate(MAX_RELATED);
    out
}

/// Greeting shown before the visitor asks anything.
pub const CHAT_GREETING: &str = "Hi! I am a friendly demo assistant that knows a bit about Zygfryd. Ask me about his skills or services.";

/// The demo SI: a canned, keyword-matched answer. No model, no network, no stored data.
pub fn chat_answer(question: &str) -> &'static str {
    let s = question.to_lowercase();
    if s.contains("skill") {
        "His strongest skills are TypeScript, Rust, Node.js and PostgreSQL. Ask me to list his services!"
    } else if s.contains("service") || s.contains("offer") || s.contains("do") {
        "He offers friendly SI chatbot embedding, accessible web front-ends, and full-stack consulting."
    } else if s.contains("hello") || s.contains("hi ") || s.contains("hey") {
        "Hello! I am the demo SI. I only pretend to know Zygfryd — ask me his role, skills or services."
    } else {
        "Nice question! In this demo I only understand a few prompts: try \"skills\", \"services\" or \"hello\". Otherwise, ask a real Zygfryd."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collections_resolve_and_doc_slugs_are_unique() {
        assert!(collection("services").is_some());
        assert!(collection("technologies").is_some());
        assert!(collection("nope").is_none());
        let mut slugs: Vec<_> = all_docs().map(|d| d.slug).collect();
        let n = slugs.len();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(
            slugs.len(),
            n,
            "doc slugs must be unique across collections"
        );
        for c in COLLECTIONS {
            for d in c.docs {
                assert_eq!(
                    d.collection, c.slug,
                    "{} sits in the wrong collection",
                    d.slug
                );
            }
        }
    }

    #[test]
    fn explicit_related_slugs_exist() {
        for d in all_docs() {
            for s in d.related_slugs {
                assert!(
                    all_docs().any(|o| o.slug == *s),
                    "{} points at missing {s}",
                    d.slug
                );
            }
        }
    }

    #[test]
    fn related_never_contains_self_or_duplicates_and_is_capped() {
        for d in all_docs() {
            let r = related(d);
            assert!(r.len() <= MAX_RELATED);
            assert!(r.iter().all(|o| o.slug != d.slug));
            let mut s: Vec<_> = r.iter().map(|o| o.slug).collect();
            s.sort_unstable();
            s.dedup();
            assert_eq!(s.len(), r.len());
        }
    }

    #[test]
    fn related_puts_explicit_references_first() {
        let d = doc("services", "si-chatbot-embedding").expect("doc");
        let r = related(d);
        assert_eq!(r[0].slug, "fullstack-consulting");
        assert_eq!(r[1].slug, "web-frontends");
    }

    #[test]
    fn chat_answers_by_keyword() {
        assert!(chat_answer("What are his SKILLS?").contains("TypeScript"));
        assert!(chat_answer("which services?").contains("consulting"));
        assert!(chat_answer("hey there").starts_with("Hello"));
        assert!(chat_answer("xyz").contains("only understand"));
    }
}
