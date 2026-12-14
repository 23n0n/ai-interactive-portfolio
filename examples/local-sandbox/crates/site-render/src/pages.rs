//! askama page structs. Every value reaches the HTML through askama's auto-escaping; the only
//! `|safe` output is the JSON-LD string built here with `<` escaped.

use askama::Template;
use site_model::{
    Block, CHAT_GREETING, COLLECTIONS, CV, Collection, ContentDoc, Cv, EXPERIENCES, Experience,
    PERSON, Person, SKILL_GROUPS, SkillGroup, TESTIMONIALS, Testimonial,
};

use crate::{Assets, Page};

#[derive(Debug, Clone, Copy)]
pub struct NavLink {
    pub href: &'static str,
    pub label: &'static str,
    pub key: &'static str,
}

pub const NAV: &[NavLink] = &[
    NavLink {
        href: "/",
        label: "Home",
        key: "home",
    },
    NavLink {
        href: "/services",
        label: "Services",
        key: "services",
    },
    NavLink {
        href: "/technologies",
        label: "Technologies",
        key: "technologies",
    },
    NavLink {
        href: "/cv",
        label: "CV",
        key: "cv",
    },
    NavLink {
        href: "/contact",
        label: "Ask SI",
        key: "contact",
    },
];

/// Shared document context read by `layouts/base.html` and the partials.
#[derive(Debug)]
pub struct Layout {
    pub title: String,
    pub description: String,
    pub active: &'static str,
    pub css: &'static str,
    pub scripts: Vec<&'static str>,
    pub json_ld: String,
    pub person: &'static Person,
    pub nav: &'static [NavLink],
    pub collections: &'static [Collection],
}

const SITE_TITLE: &str = "Zygfryd Niewiadomski-Nieśmiałek — Interactive Portfolio";
const SITE_DESCRIPTION: &str = "Zygfryd Niewiadomski-Nieśmiałek — interactive portfolio demo. Services, technologies, and a friendly SI chat.";

fn layout(
    title: Option<&str>,
    active: &'static str,
    assets: &Assets,
    scripts: Vec<&'static str>,
) -> Layout {
    Layout {
        title: match title {
            Some(t) => format!("{t} — {}", PERSON.full_name),
            None => SITE_TITLE.to_owned(),
        },
        description: SITE_DESCRIPTION.to_owned(),
        active,
        css: assets.site_css,
        scripts,
        json_ld: json_ld(),
        person: &PERSON,
        nav: NAV,
        collections: COLLECTIONS,
    }
}

/// schema.org Person + WebSite graph. Built from constants; `<` is escaped so the string can never
/// close the script element.
fn json_ld() -> String {
    let skills = SKILL_GROUPS[0]
        .skills
        .iter()
        .map(|s| format!("\"{s}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        concat!(
            "{{\"@context\": \"https://schema.org\", \"@graph\": [",
            "{{\"@type\": \"Person\", \"@id\": \"https://demo.invalid/#person\", \"name\": \"{name}\", ",
            "\"jobTitle\": \"{role}\", \"description\": \"Interactive portfolio demo persona. Placeholder content — not a real person.\", ",
            "\"knowsAbout\": [{skills}, \"SI chatbots\"]}}, ",
            "{{\"@type\": \"WebSite\", \"@id\": \"https://demo.invalid/#website\", \"url\": \"https://demo.invalid/\", ",
            "\"name\": \"{title}\", \"publisher\": {{\"@id\": \"https://demo.invalid/#person\"}}}}]}}"
        ),
        name = PERSON.full_name,
        role = PERSON.role.replace('&', "\\u0026"),
        skills = skills.replace('&', "\\u0026"),
        title = SITE_TITLE,
    )
    .replace('<', "\\u003c")
}

/// Flat view of a content block, so templates branch on a string instead of matching enums.
#[derive(Debug)]
pub struct BlockView {
    pub kind: &'static str,
    pub text: &'static str,
    pub title: Option<&'static str>,
    pub tone: &'static str,
    pub items: &'static [&'static str],
}

fn block_view(b: &Block) -> BlockView {
    let base = BlockView {
        kind: "p",
        text: "",
        title: None,
        tone: "",
        items: &[],
    };
    match *b {
        Block::P(text) => BlockView {
            kind: "p",
            text,
            ..base
        },
        Block::H2(text) => BlockView {
            kind: "h2",
            text,
            ..base
        },
        Block::H3(text) => BlockView {
            kind: "h3",
            text,
            ..base
        },
        Block::List { ordered, items } => BlockView {
            kind: if ordered { "ol" } else { "ul" },
            items,
            ..base
        },
        Block::Checklist(items) => BlockView {
            kind: "checklist",
            items,
            ..base
        },
        Block::Callout { tone, title, text } => BlockView {
            kind: "callout",
            text,
            title,
            tone: tone.class(),
            ..base
        },
    }
}

/// The chat as rendered on the server: the greeting, and the question and canned answer when the
/// form was submitted. The chat island takes over the same markup when JavaScript runs.
#[derive(Debug)]
pub struct Chat {
    pub action: String,
    pub greeting: &'static str,
    pub question: Option<String>,
    pub answer: Option<&'static str>,
}

fn chat(action: &str, question: Option<&str>) -> Chat {
    Chat {
        action: action.to_owned(),
        greeting: CHAT_GREETING,
        question: question.map(str::to_owned),
        answer: question.map(site_model::chat_answer),
    }
}

#[derive(Template, Debug)]
#[template(path = "pages/home.html")]
struct HomeTpl {
    layout: Layout,
    person: &'static Person,
    skill_groups: &'static [SkillGroup],
    experiences: &'static [Experience],
    collections: &'static [Collection],
    testimonials: &'static [Testimonial],
}

#[derive(Template, Debug)]
#[template(path = "pages/collection.html")]
struct CollectionTpl {
    layout: Layout,
    collection: &'static Collection,
}

#[derive(Template, Debug)]
#[template(path = "pages/doc.html")]
struct DocTpl {
    layout: Layout,
    doc: &'static ContentDoc,
    blocks: Vec<BlockView>,
    related: Vec<&'static ContentDoc>,
    chat: Chat,
}

#[derive(Template, Debug)]
#[template(path = "pages/contact.html")]
struct ContactTpl {
    layout: Layout,
    person: &'static Person,
    chat: Chat,
}

#[derive(Template, Debug)]
#[template(path = "pages/cv.html")]
struct CvTpl {
    layout: Layout,
    person: &'static Person,
    cv: &'static Cv,
    skill_groups: &'static [SkillGroup],
    experiences: &'static [Experience],
    services: &'static [ContentDoc],
}

#[derive(Template, Debug)]
#[template(path = "pages/not_found.html")]
struct NotFoundTpl {
    layout: Layout,
}

fn finish(status: u16, r: askama::Result<String>) -> Page {
    match r {
        Ok(html) => Page { status, html },
        // Templates are compile-time checked; a runtime failure is a bug, answered as 500.
        Err(_) => Page {
            status: 500,
            html: "<!DOCTYPE html><title>Error</title><p>Something went wrong.</p>".to_owned(),
        },
    }
}

pub fn home(a: &Assets) -> Page {
    let t = HomeTpl {
        layout: layout(None, "home", a, vec![a.motion_js]),
        person: &PERSON,
        skill_groups: SKILL_GROUPS,
        experiences: EXPERIENCES,
        collections: COLLECTIONS,
        testimonials: TESTIMONIALS,
    };
    finish(200, t.render())
}

pub fn collection(c: &'static Collection, a: &Assets) -> Page {
    let t = CollectionTpl {
        layout: layout(Some(c.title), c.slug, a, vec![]),
        collection: c,
    };
    finish(200, t.render())
}

pub fn doc(d: &'static ContentDoc, q: Option<&str>, a: &Assets) -> Page {
    let path = format!("/{}/{}", d.collection, d.slug);
    let t = DocTpl {
        layout: layout(Some(d.title), d.collection, a, vec![a.chat_js]),
        doc: d,
        blocks: d.blocks.iter().map(block_view).collect(),
        related: site_model::related(d),
        chat: chat(&path, q),
    };
    finish(200, t.render())
}

pub fn contact(q: Option<&str>, a: &Assets) -> Page {
    let t = ContactTpl {
        layout: layout(Some("Ask SI"), "contact", a, vec![a.chat_js]),
        person: &PERSON,
        chat: chat("/contact", q),
    };
    finish(200, t.render())
}

pub fn cv(a: &Assets) -> Page {
    let services = site_model::collection("services").map_or(&[][..], |c| c.docs);
    let t = CvTpl {
        layout: layout(Some("CV"), "cv", a, vec![a.motion_js]),
        person: &PERSON,
        cv: &CV,
        skill_groups: SKILL_GROUPS,
        experiences: EXPERIENCES,
        services,
    };
    finish(200, t.render())
}

pub fn not_found(a: &Assets) -> Page {
    let t = NotFoundTpl {
        layout: layout(Some("Not found"), "", a, vec![]),
    };
    finish(404, t.render())
}
