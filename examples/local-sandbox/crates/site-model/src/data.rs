//! The fictional persona and its content. Placeholder data: replace before any real launch.

use crate::{
    Block, Collection, ContentDoc, Cv, Education, Experience, Person, SkillGroup, Testimonial, Tone,
};

pub const PERSON: Person = Person {
    first_name: "Zygfryd",
    full_name: "Zygfryd Niewiadomski-Nieśmiałek",
    initials: "ZN",
    role: "Full-Stack Tinkerer & Friendly SI Enthusiast",
    brand: "I turn vague ideas into working software and teach SI to introduce me before I do.",
    about: "A self-described professional generalist with a soft spot for clean code, warm design and chatbots that do not judge you. I have spent years bridging the gap between \"it works on my machine\" and \"it works for everyone.\"",
    tagline: "Recruiters remember me because I once explained microservices to a grandmother. Clients remember me because the thing shipped.",
    location: "Warsaw, Poland (placeholder)",
    email: "hello@placeholder.example",
    github: "https://github.com/",
    linkedin: "https://linkedin.com/",
};

pub const EXPERIENCES: &[Experience] = &[
    Experience {
        role: "Lead Software Engineer (placeholder)",
        company: "Somewhere Good",
        period: "2022 — present",
        summary: "Leading a small team building an internal SI assistant nobody fears.",
        highlights: &[
            "Cut onboarding time 40% with an internal knowledge-base chatbot.",
            "Drove the team to 95% test coverage without anyone crying.",
        ],
    },
    Experience {
        role: "Senior Developer (placeholder)",
        company: "Another Fine Place",
        period: "2019 — 2022",
        summary: "Full-stack work across TypeScript, Python and a stubborn legacy API.",
        highlights: &[
            "Rewrote a painful checkout flow; conversion went up, cursing went down.",
            "Introduced code review habits that outlived me (probably).",
        ],
    },
    Experience {
        role: "Junior Developer (placeholder)",
        company: "First Steps Ltd.",
        period: "2017 — 2019",
        summary: "Where I learned that \"it works\" and \"it is done\" are different things.",
        highlights: &[
            "Fixed 200+ bugs, most of them my own. Progress.",
            "Built the internal tool everyone actually used.",
        ],
    },
];

pub const SKILL_GROUPS: &[SkillGroup] = &[
    SkillGroup {
        label: "strong",
        title: "Strong",
        skills: &["TypeScript", "Rust", "Node.js", "PostgreSQL", "HTML & CSS"],
    },
    SkillGroup {
        label: "moderate",
        title: "Moderate",
        skills: &["Python", "Docker", "GraphQL", "Cloudflare Workers", "Deno"],
    },
    SkillGroup {
        label: "gap",
        title: "Honest gaps",
        skills: &[
            "Go (learning)",
            "Kubernetes (respecting from a distance)",
            "Figma magic",
        ],
    },
];

pub const TESTIMONIALS: &[Testimonial] = &[
    Testimonial {
        name: "A. Recruiter (placeholder)",
        role: "Talent Partner",
        quote: "Zygfryd explained our stack better in five minutes than some candidates in an hour. Instant yes.",
    },
    Testimonial {
        name: "B. Client (placeholder)",
        role: "Product Owner",
        quote: "The chatbot actually sounds like a person. Our users stopped emailing us for basics. Win.",
    },
    Testimonial {
        name: "C. Colleague (placeholder)",
        role: "Engineer",
        quote: "Code reviews with Zygfryd are the only ones that end with us both laughing.",
    },
];

const SERVICES: &[ContentDoc] = &[
    ContentDoc {
        slug: "si-chatbot-embedding",
        collection: "services",
        title: "Friendly SI Chatbot Embedding",
        description: "I add a helpful, on-brand chatbot to your site without the robot vibes.",
        intro: "A support or \"ask me anything\" bot that sounds like your brand, not a call center from 2009.",
        tags: &["si", "chat", "frontend"],
        related_slugs: &["fullstack-consulting", "web-frontends"],
        blocks: &[
            Block::P(
                "The internet is full of chatbots that feel like talking to a tax form. I build the other kind.",
            ),
            Block::H2("What you get"),
            Block::List {
                ordered: false,
                items: &[
                    "A chatbot grounded in your real content, not vibes",
                    "Clear \"I do not know\" answers instead of confident nonsense",
                    "A design that matches your brand and accessibility needs",
                    "Usage analytics so you know it is helping",
                ],
            },
            Block::Callout {
                tone: Tone::Si,
                title: Some("Honest note"),
                text: "It will not pretend to be human. Humans find that less creepy.",
            },
            Block::Checklist(&[
                "Scope & content mapping",
                "Design + copy",
                "Integration & training",
                "Handover docs",
            ]),
        ],
    },
    ContentDoc {
        slug: "web-frontends",
        collection: "services",
        title: "Accessible Web Front-Ends",
        description: "Fast, standards-based pages that work without JavaScript and do not rot in six months.",
        intro: "Interfaces people actually enjoy using, built on plain HTML and CSS with a little script where it helps.",
        tags: &["html", "css", "frontend"],
        related_slugs: &["si-chatbot-embedding", "fullstack-consulting"],
        blocks: &[
            Block::P(
                "I build and rescue web front-ends with semantic HTML, hand-written CSS and a lot of care for the edges.",
            ),
            Block::H2("Approach"),
            Block::List {
                ordered: false,
                items: &[
                    "Every page works before any script loads",
                    "Accessible by default, animated only when it helps",
                    "Performance budgets we actually measure",
                ],
            },
        ],
    },
    ContentDoc {
        slug: "fullstack-consulting",
        collection: "services",
        title: "Full-Stack Consulting",
        description: "A friendly second pair of eyes on architecture, security and \"why is this slow\".",
        intro: "You have a product and a gnawing feeling something is off. I help find what, and fix it.",
        tags: &["consulting", "architecture", "security"],
        related_slugs: &["web-frontends", "si-chatbot-embedding"],
        blocks: &[
            Block::P(
                "Sometimes you need an outsider who is on your side. I review codebases, architecture and roadmaps.",
            ),
            Block::H2("Common wins"),
            Block::List {
                ordered: false,
                items: &[
                    "Found the real bottleneck (rarely the one you guessed)",
                    "Harden auth and data access",
                    "Turn a painful API into a calm one",
                ],
            },
            Block::Callout {
                tone: Tone::Warn,
                title: Some("My bias"),
                text: "I will tell you when something should be simpler. That is the job.",
            },
        ],
    },
];

const TECHNOLOGIES: &[ContentDoc] = &[
    ContentDoc {
        slug: "typescript",
        collection: "technologies",
        title: "TypeScript",
        description: "My default language for anything that lives longer than a weekend.",
        intro: "TypeScript is the seatbelt I stopped noticing — until a codebase without it throws me.",
        tags: &["language", "frontend", "backend"],
        related_slugs: &["rust", "postgresql"],
        blocks: &[
            Block::P(
                "I have written TypeScript daily for years across front-ends, APIs and scripts.",
            ),
            Block::H2("Where I use it"),
            Block::List {
                ordered: false,
                items: &[
                    "Edge functions",
                    "Node.js services",
                    "Shared type packages between teams",
                ],
            },
        ],
    },
    ContentDoc {
        slug: "rust",
        collection: "technologies",
        title: "Rust",
        description: "Types, ownership and the discipline to keep the server boring where it counts.",
        intro: "Rust rewards restraint. I bring the restraint, and the tests.",
        tags: &["language", "backend"],
        related_slugs: &["typescript", "postgresql"],
        blocks: &[Block::P(
            "Server-side rendering on the edge, small command-line tools and build tooling.",
        )],
    },
    ContentDoc {
        slug: "postgresql",
        collection: "technologies",
        title: "PostgreSQL",
        description: "Row-level security, views and data that is treated like the asset it is.",
        intro: "I care about data safety as much as I care about a pretty UI — more, actually.",
        tags: &["database", "backend", "security"],
        related_slugs: &["typescript", "supabase"],
        blocks: &[Block::P(
            "Schema design, queries, and securing data at the database layer with RLS.",
        )],
    },
    ContentDoc {
        slug: "supabase",
        collection: "technologies",
        title: "Supabase",
        description: "Postgres + Auth + Storage that removes the boring parts of building.",
        intro: "The reference architecture for this very demo is built on a Supabase-shaped mental model.",
        tags: &["backend", "baas", "security"],
        related_slugs: &["postgresql", "typescript"],
        blocks: &[
            Block::P(
                "A demo note: this local build uses a typed in-process data module, but the data model mirrors a Supabase schema.",
            ),
            Block::Callout {
                tone: Tone::Info,
                title: Some("Why"),
                text: "Same shapes, same boundaries — swapping in a real backend later is mechanical.",
            },
        ],
    },
];

pub const COLLECTIONS: &[Collection] = &[
    Collection {
        slug: "services",
        title: "Services",
        description: "The useful things I do for teams and clients — each described honestly, with no surprise fine print.",
        docs: SERVICES,
    },
    Collection {
        slug: "technologies",
        title: "Technologies",
        description: "Tools I reach for and the honest level of comfort I have with each. No proficiency-bars theater.",
        docs: TECHNOLOGIES,
    },
];

pub const CV: Cv = Cv {
    headline: "Full-Stack Developer · Friendly SI Specialist",
    summary: "Practical full-stack developer who ships warm, accessible interfaces and pragmatic SI tools. Known for clear communication, honest estimates and code reviews that do not hurt.",
    certifications: &[
        "AWS Cloud Practitioner (placeholder)",
        "Web accessibility certification (placeholder)",
    ],
    education: &[Education {
        degree: "MSc Computer Science (placeholder)",
        school: "A Fine University",
        period: "2013 – 2017",
    }],
    notes: "Placeholder CV. Replace achievements and links before a real application.",
};
