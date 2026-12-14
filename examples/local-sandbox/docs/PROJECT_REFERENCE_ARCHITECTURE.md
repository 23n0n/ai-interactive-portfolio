# Demo Interactive Portfolio — Project Reference

Local demo build of the `interactive-portfolio` skill. Approved design v2.

## Stack (see adr/ADR-0001-local-data-demo.md for deviations)
- Rust 1.100.1 (pinned in `rust-toolchain.toml`, `wasm32-unknown-unknown` target), Cargo workspace
  with a committed `Cargo.lock`
- `crates/site-worker` — Cloudflare Worker on workers-rs 0.9, built by `worker-build --release`
- `crates/site-render` — route table + askama 0.16 templates (`templates/`), compile-time checked,
  auto-escaped
- `crates/site-model` — typed local data module (replaces Supabase in demo)
- `crates/xtask` — host-only build: `cargo run -p xtask -- build`
- Native HTML5 + hand-written CSS (`styles/`) + two vanilla ES-module islands (`islands/`)
- Wrangler 4, pinned in `package.json` and run as `npx wrangler dev` (local mode only)

## Request flow
1. The asset layer serves `/assets/*`, `/fonts/*`, `/llms.txt`, `/robots.txt`, `/sitemap.xml`
   from `dist/site` (`run_worker_first` exclusions in `wrangler.jsonc`).
2. Every other request reaches the Worker: methods other than GET/HEAD answer 405; a path with
   upper case or a trailing slash answers 301 to its canonical form
   (`site_render::canonical_redirect`).
3. `site_render::render(path, q, assets)` returns status + HTML; unknown paths render the 404 page
   with status 404.
4. The Worker adds the security headers and CSP (`crates/site-worker/src/headers.rs`) and
   `cache-control` (`no-cache`, or `no-store` when the page echoes a chat question).

## Build
`cargo run -p xtask -- build` validates and reads every input first, then replaces `dist/site`
with a copy of `public/`, concatenates `styles/` in the explicit `CSS_ORDER` (a stylesheet missing
from the list fails the build), strips comments, writes content-hashed
`assets/site.<hash>.css`, `assets/motion.<hash>.js`, `assets/chat.<hash>.js`, and writes
`dist/asset-paths.rs`. `crates/site-worker/build.rs` compiles those URLs in; without the file it
uses the development defaults (`site_render::Assets::DEV`).

## Design system (design v2, approved)
- **Palette:** purple/creative, light-only. Cream bg `#faf9fc`, ink text `#2a2333`, primary purple
  ramp (`#c4b5fd`…`#6d28d9`), SI lime accent (`#84cc16`), warm amber callouts. All colours are
  custom properties in `styles/tokens.css`.
- **Voice:** witty + warm. **Density:** rich.
- **Motion:** typewriter effect in the Main Character section + gentle scroll-reveal, both added by
  the motion island and disabled under `prefers-reduced-motion`. Without JavaScript the full text
  and every section are visible.
- **Fonts:** Libron — OFL, self-hosted from `public/fonts` (display and body; upstream ships four
  styles, so 500/600 weights resolve to 400/700). Accents use the system mono stack. No font is
  fetched from a third party at runtime.

## Class contract
Stylesheets: `tokens.css` (custom properties), `public/fonts.css`, `base.css` (elements, skip
link, `.container`, `.page`, utilities `.center .spaced .small .capitalize`), `layout.css`,
`components.css`, `chat.css`, `motion.css`, `print.css`.

| Class | Meaning |
|---|---|
| `.site-header`, `.site-nav`, `.brand`, `.nav-links`, `.nav-link`, `.is-active` | Sticky header and desktop navigation; the active link also carries `aria-current="page"` |
| `.nav-mobile`, `.nav-mobile__toggle`, `.nav-mobile__panel` | Mobile menu as a native `<details>` (no script) |
| `.site-footer`, `.footer-*`, `.fine-print` | Footer |
| `.hero`, `.hero__title`, `.hero__role`, `.portrait*`, `.pill` | Main Character section |
| `.section`, `.section--tight`, `.section--bottom`, `.section__head`, `.panel`, `.card`, `.card--link`, `.card__title`, `.grid--2`, `.grid--3`, `.stack` | Page rhythm and cards |
| `.h1`, `.h2`, `.h3`, `.lead`, `.muted`, `.eyebrow`, `.period`, `.tagline`, `.link-more` | Type roles |
| `.btn` + `.btn--primary` / `--outline` / `--si` / `--ink`, `.btn--lg` | Buttons and button-styled links |
| `.tags`, `.tag`, `.tag--soft`, `.breadcrumb` | Tags and breadcrumbs |
| `.prose`, `.checklist`, `.callout` + `--info` / `--warn` / `--si`, `.related` | Typed content blocks of a document |
| `.chat`, `.chat__bar`, `.chat__log`, `.chat__msg` + `--si` / `--user` / `--typing`, `.chat__form`, `.chat__input` | Demo SI chat |
| `.cv`, `.cv__*`, `.cv-toolbar`, `.no-print` | CV page and print layout |

Behaviour hooks (read by islands, never styled by themselves): `data-typewriter`, `.reveal`
(the island adds `.is-pending` only to sections still below the fold), `data-print` (button
rendered `hidden`; the island shows it), `data-island="chat"`.

## Islands
- `islands/motion/motion.js` (home, CV): typewriter, reveal, print button.
- `islands/chat/chat.js` (contact, document pages): intercepts the chat form, requests the same
  page with `?q=` via `fetch()` and appends the answer the server rendered, so the answer logic
  exists only in Rust. Without the island the form submits normally and the server renders the
  answer into the page.

Loaded with `<script type="module">` at the end of `<body>`, only on the pages that use them.

## Routes
| Path | Page |
|---|---|
| `/` | Home (Main Character/typewriter, about, skills, experience, collections preview, testimonials) |
| `/services` | Services hub |
| `/services/:slug` | Service doc |
| `/technologies` | Technologies hub |
| `/technologies/:slug` | Technology doc |
| `/contact` | Contact + demo SI chat (`?q=` renders an answer) |
| `/cv` | CV (English) — printable via Print/Save-as-PDF |
| anything else | 404 |

Content hubs/docs are **data** rendered on the server (typed blocks in `site_model::Block`,
flattened by `site-render` for `templates/pages/doc.html`); related links resolve by explicit refs
+ backlinks + tag matches, at most six (`site_model::related`).

## Placeholder notice
Identity, roles, testimonials, email/socials and all body copy are fictional demo content for the
persona **Zygfryd Niewiadomski-Nieśmiałek**. Must be replaced before any real launch.

## Machine-readable + accessibility surfaces (demo)
- Static (served from `public/`): `robots.txt`, `sitemap.xml`, `llms.txt`; a test keeps
  `sitemap.xml` and `llms.txt` equal to the route table.
- JSON-LD (`schema.org` `Person` + `WebSite` graph) in every page head, built in Rust with `<`
  escaped.
- Accessibility: skip-to-content link, `main` landmark (`tabindex="-1"`), `aria-label`s,
  `aria-current` on the active link and breadcrumb, focus-visible rings, semantic landmarks,
  native `<details>` menu; all animation disabled under `prefers-reduced-motion`.
- Anchors: pages are rendered on the server, so a deep link such as `/#skills` is resolved by the
  browser itself; `html { scroll-padding-top: 5rem }` keeps the target clear of the sticky header.

## Security headers (shipped, not claimed as a boundary)
`content-security-policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self';
font-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'`,
plus `x-content-type-options`, `referrer-policy`, `x-frame-options`, `cross-origin-opener-policy`,
`permissions-policy`, `strict-transport-security`. No inline script, style attribute or handler
exists in any page (tested).

## Verification
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo test --workspace` (24 tests):
  - `site-model`: collections resolve, doc slugs unique, explicit related slugs exist, related
    links never self-reference, stay unique and ≤6, explicit refs first, chat keyword answers;
  - `site-render/tests/routes.rs`: every public route renders with layout, skip link and nav, the
    home page carries `#skills #experience #catalog #testimonials`, active link marked, unknown
    paths 404, chat answers without JavaScript, questions escaped and capped at 200 chars, content
    blocks and related links render, canonical redirects, sitemap/llms parity;
  - `site-worker`: CSP strict, headers unique, chat answers not cached, rendered pages need
    nothing the CSP forbids;
  - `xtask`: CSS/JS stripping, content hashes, `CSS_ORDER` in sync with `styles/`, islands exist,
    generated `asset-paths.rs` shape.
- `cargo check -p site-worker --target wasm32-unknown-unknown`.
- `cargo run -p xtask -- build`.

## Security status
This is a **local demo**: no auth, no RLS, no edge functions, no secrets. No security boundary is
claimed. Real hardening is out of scope until the build moves to the full stack with real accounts.
