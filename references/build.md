# references/build.md — scaffold, data layer, sections, content model, features

Load this at **Stage 3 (Build)**, for the scaffold, data-layer gate, section, content-model and
feature sub-stages. Load `references/pitfalls.md` alongside it. Load `references/schema/*` **only**
for the data-layer sub-stage, and never load `references/deploy.md` here — the progressive-loading
rules are in `AGENTS.md` §8.

Stage 3 turns the approved design contract into a working site on a private preview link. Run the
sub-stages in order; each gate (§6) must be green before the next. The stack is frozen
(`AGENTS.md` §6–§7) except the SI provider, which is the owner's choice — no silent swaps either
way; a change that genuinely cannot be made on this stack stops and asks the owner, then is recorded.

Machine-readable routes (`llms.txt`, `sitemap.xml`, markdown negotiation, `.well-known/`), JSON-LD
and SERP meta are **not** in this file — they belong to `references/distribute.md` (Stage 5). The
`sitemap` edge function is still **deployed** here, in the Stage 3 inventory below, like every other
function; what Stage 5 owns is the surface it produces, not the deployment.

## 1. Scaffold

Reference stack, verbatim — do not substitute a layer except the SI provider, which is the owner's
choice:

| Layer | Reference choice |
|---|---|
| Hosting | Cloudflare Workers + Static Assets (`ASSETS` binding) + Wrangler 4 |
| Server | One Rust Worker (workers-rs, built by `worker-build --release`) that renders every HTML page server-side |
| Templates | askama (compile-time, auto-escaped) in `templates/` |
| Front end | Native HTML5 — every page works without JavaScript; small vanilla ES-module islands for the rest |
| Styling | Hand-written CSS in `styles/`: `tokens.css` + a documented class contract; self-hosted subset woff2 fonts |
| Build | Rust `xtask` (`cargo run -p xtask -- build`): hashed, minified assets in `dist/site` plus `dist/asset-paths.rs`; no bundler, no Node build step |
| Data | Supabase (Postgres + RLS, Auth, Storage, Edge Functions on Deno) — the Worker reads public data server-side |
| Protection | Cloudflare Turnstile |
| Toolchain | Rust stable pinned in `rust-toolchain.toml`, `Cargo.lock` committed, Wrangler 4; Node only for Wrangler and the islands' `node --test` |
| SI features | The owner's choice; **DeepSeek** is the reference, called server-side, key held server-side |

**Prerequisites** — install and verify these before the first `cargo new`. None of the versions
below are guesswork (CI pins the Supabase CLI):

| Tool | Version | Install | Check |
|---|---|---|---|
| Rust (rustup) | the stable release pinned in `rust-toolchain.toml`, with the `wasm32-unknown-unknown` target, `rustfmt` and `clippy` | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh`; the pin file makes rustup fetch the rest | `rustc -V` and `rustup target list --installed` |
| worker-build | **newest 0.x matching the `worker` crate series** — resolve it, never pin an older release (`AGENTS.md` §7) | `cargo install worker-build --locked` | `worker-build --version` |
| Node.js | **newest LTS** — needed only for Wrangler and the islands' jsdom tests, never to build the site | macOS: `brew install node`; Windows: installer from https://nodejs.org (LTS); Linux: `nvm install --lts` | `node -v` → the newest LTS or newer |
| Wrangler | **newest 4.x available** — the stack freezes the major, not the release (`AGENTS.md` §7) | a `devDependency` of the minimal `package.json`, run as `npx wrangler` | `npx wrangler --version` → `4.x` |
| git | any current release | `brew install git` (macOS) or your package manager | `git --version` |
| Supabase CLI | **newest available** — CI pins the same version so local and CI agree; a mismatch breaks `supabase db push` (`AGENTS.md` §7) | `brew install supabase/tap/supabase` (or `npm i -g supabase`) | `supabase --version` |
| Deno | newest 2.x — edge functions and their tests | `brew install deno` (or the installer at https://deno.com) | `deno --version` |

Verify before you start:

```sh
rustc -V && rustup target list --installed && worker-build --version && node -v && npx wrangler --version && git --version && supabase --version
```

Expect a version on every line and `wasm32-unknown-unknown` in the target list. A package manager's
own `rustc` usually has no `wasm32` standard library and ignores `rust-toolchain.toml` — put the
rustup toolchain first on `PATH` (`references/pitfalls.md` C5).

Versions: the stack freezes majors, not releases (`AGENTS.md` §7). Resolve the newest `worker`
(workers-rs), `askama`, `worker-build`, Wrangler 4.x and the Rust stable release, then **record
them in the manifest** (`references/state-layout.md`) and keep them in `Cargo.lock`, the pin file
and `package.json`.

**Repository layout** (the shape the later stages, the gates and `references/deploy.md` assume):

```text
Cargo.toml  Cargo.lock  rust-toolchain.toml  deny.toml
wrangler.jsonc  budgets.json  package.json  package-lock.json
crates/
  site-model/    typed data (documents, blocks, sections); no I/O, no HTML
  site-render/   route table + askama page structs (+ askama.toml); pure functions of typed data
  site-worker/   HTTP entry, routing, headers, CSP, cache, Supabase reads, build.rs
  sanitizer/     the HTML allow-list (the only raw-HTML producer)
  contracts/     contract tests: routes, headers, escaping, classes, islands, wasm graph
  xtask/         build tooling: assets, hashing, budgets, deploy-config, live checks
templates/       askama: layouts/  partials/  pages/  blocks/  errors/  admin/
islands/         <name>/<name>.js + tests/*.test.js   (core/ holds boot.js and shared helpers)
styles/          tokens.css  public/  admin/  CLASSES.md
static/          byte-static files copied into dist/ (favicon, robots, security.txt)
contracts/       routes.yaml and the written contracts the tests read
vendor/          third-party browser code with its licence notes (editor, if any)
supabase/        migrations/  functions/  config.toml
dist/            build output — git-ignored, never committed
```

Rules for the split: `site-model` and `site-render` depend on no I/O crate; only `site-worker`
touches `worker`. Host-only crates (`contracts`, `xtask`, and any generator) must **never** become
normal dependencies of `site-worker` — the Worker's wasm graph has to stay small, and a contract
test enforces it (`cargo tree -p site-worker --target wasm32-unknown-unknown` must list none of
them).

Steps:

1. `git init`; write `rust-toolchain.toml` (stable channel, `wasm32-unknown-unknown`, `rustfmt`,
   `clippy`), a workspace `Cargo.toml` (`resolver = "3"`, edition 2024, shared dependency versions in
   `[workspace.dependencies]`, `unsafe_code = "forbid"`, `dbg_macro`/`todo`/`unimplemented` denied)
   and a release profile tuned for size (`opt-level = "z"`, `lto`, `codegen-units = 1`,
   `panic = "abort"`; **do not set `strip`** — `worker-build` needs the custom sections).
2. Create the six crates. Write `crates/site-render/askama.toml` with `dirs = ["../../templates"]` (relative to the crate, which
   is where askama reads it) and keep the default HTML auto-escape.
3. `site-model`: the typed shapes for profile, sections, `ContentDoc` and blocks. `site-render`:
   the route table (one row per route: path pattern, method, cache class, allowed query names,
   `serve: worker | asset`) and one askama struct per page, plus `layouts/base.html` (skip link,
   one `h1`, landmarks, the hashed inline theme-boot script, `<script type="module">` boot at the end
   of `<body>`).
4. `site-worker`: `fetch` entry, route dispatch from the route table, security headers and CSP,
   Cache API, Supabase reads, `build.rs` that includes `dist/asset-paths.rs` (with a fallback empty table when the file is
   absent, so `cargo test` works before `xtask build`). Public Supabase values
   and secrets are **runtime Worker secrets** (`wrangler secret put`), never build variables;
   `wrangler.jsonc` has no `vars` and nothing secret-looking.
5. `xtask build`: bundles `styles/` into one hashed stylesheet, copies `islands/**` and `vendor/**`
   as one hashed module tree, copies `static/**`, writes `dist/site/**`, `dist/manifest.json`,
   `dist/csp-hashes.rs` and `dist/asset-paths.rs`. **Order is load-bearing: assets first, then the
   Worker**, because the hashed URLs are compiled into it.
6. `wrangler.jsonc`: worker name, `main` pointing at the `worker-build` output, `assets` with
   `binding: "ASSETS"`, `html_handling: "auto-trailing-slash"`, `not_found_handling: "none"` and a
   `run_worker_first` list derived from the route table (every HTML route goes to the Worker;
   only byte-static files are served straight from assets), the `CONTENT_VERSION` KV binding, and a
   `preview` environment (persistent `workers.dev`, `noindex`). **Bindings do not inherit into
   `env.*`** — repeat them in every environment (`references/pitfalls.md` G2).
7. Minimal `package.json` (`wrangler`, `jsdom`; nothing else) with a `test:islands` script, a
   committed lockfile, and `.npmrc` with `registry=https://registry.npmjs.org/` (§1.1).
8. Generate `Cargo.lock` and the npm lockfile and commit both. Add `deny.toml` (advisories, licences,
   bans) so `cargo-deny` can run in CI.

### 1.1 Dependency source hygiene — public registries only

**Rule: resolve every crate from crates.io and every npm package from `registry.npmjs.org`. Never
ship a lockfile that resolves through a private mirror or a sandbox cache, and commit both
lockfiles.**

Why: some SI/cloud scaffolds pin a lockfile to a private mirror that GitHub Actions runners cannot
reach. The first fresh `cargo build --locked` or `npm ci` in CI then fails with `403`, so CI breaks
**silently**, and every dependency bump fails the same way (Dependabot included). The failure is
invisible locally, where the mirror is reachable.

Procedure:

1. Add `.npmrc` with `registry=https://registry.npmjs.org/`; leave `.cargo/config.toml` free of
   `[source]` replacement and `[registries]` blocks.
2. Delete and regenerate both lockfiles; grep them for any host other than `crates.io`,
   `index.crates.io` and `registry.npmjs.org`.
3. Confirm `cargo build --locked` and `npm ci` are green **in CI**, not only locally.
4. All runtime dependencies are public. There is no reason to depend on a third-party mirror.

### 1.2 Scaffold gate

```sh
cargo fmt --all --check \
  && cargo clippy --workspace --all-targets --locked -- -D warnings \
  && cargo test --workspace --locked \
  && cargo run --locked -p xtask -- build \
  && (cd crates/site-worker && worker-build --release) \
  && npm ci && npm run test:islands \
  && npx wrangler deploy --dry-run --config wrangler.jsonc
```

All green, the wasm-graph contract test included, and `npx wrangler dev --local` (with
`CLOUDFLARE_API_TOKEN` unset) serves `/` with a `200`, a strict CSP header and the page readable with
JavaScript disabled. The committed `.npmrc` pins the public registry; a scaffold that ships without
it is not complete. Do not start Stage 3.2 until this passes.

## 2. Data layer — gate only

**No DDL in this file.** The schema is frozen in `DATABASE_SCHEMA.md` and split by domain in
`references/schema/`. Load `references/schema/README.md` first for the domain map and load order,
then the domain you need — never the whole schema at once. Committed SQL migrations remain the
single source of truth.

| Need | Load |
|---|---|
| Profile domain tables | `references/schema/profile.md` |
| Content / KB tables + `ContentDoc` shape | `references/schema/content.md` |
| SI, cache, ops tables | `references/schema/si-ops.md` |
| Roles, views, RPCs, grants, storage, edge-function matrix | `references/schema/access.md` |
| Seed rows and migration order | `references/schema/seeds.md` |
| RLS audit A–H | `references/schema/audit.md` |

Steps:

1. Turn the frozen schema into committed SQL migrations `supabase/migrations/NNNN_*.sql`.
2. Authenticate the Supabase CLI **before** linking: `supabase login --token <PAT>`. Without it,
   `supabase db push` fails with `Access token not found`. If `supabase link` prompts for the
   database password, supply it via `SUPABASE_DB_PASSWORD`.
3. `supabase db push` — every migration applies cleanly.
4. Create the admin account on the owner's email domain and set its `app_metadata` to
   `{"role": "admin"}` (`is_admin()` reads `auth.jwt() -> 'app_metadata' ->> 'role'`). Wire
   **Authentication → Hooks → Customize Signup** to `hook_restrict_signup_by_email_domain`; the
   `check_email_domain` BEFORE INSERT trigger enforces the domain even without the hook, but the
   real control is the one you set first: **`enable_signup = false`**, with the admin provisioned
   by hand and an immutable user-id allowlist checked beside `is_admin()` — domain restriction is
   defence in depth, not identity authorization (`DATABASE_SCHEMA.md` §1).
5. Populate the profile and content domains **through the admin surface** — the profile singleton,
   experiences, skills, gaps, recommendations, the private SI context (`values_culture`,
   `faq_responses`, `si_instructions`) and the `cv_settings` row. Nothing renders until this data
   exists.
6. Prove the access model with a raw anon client, not with eyeballs.

Gate: migrations apply cleanly; **public read works** (public views and `get_public_*` RPCs return
data, not a permission error); **anonymous write is denied** on every table; the admin path works —
the three behavioural probes of `DATABASE_SCHEMA.md` §12 G: anon reads public views only, the
non-admin authenticated probe fails on private reads and admin writes, and the admin JWT reads the
admin tables and `abuse_alerts` succeed while `admin_audit` stays read-only; signup is disabled
(`enable_signup = false`); a foreign-domain attempt is refused as defence in depth. Keep the
raw-client evidence — it is re-run at the Stage 6 audit.

## 3. Sections

Build only from the approved design system. No new sections, no copied layout.

Section list and order (home page):

1. Navigation
2. Main Character — carries the "Ask about my work" CTA
3. About
4. Skills matrix
5. Experience timeline
6. Testimonials / recommendations
7. Just-for-fun links
8. Disclaimer
9. Contact surface
10. Footer

The list above is the design's core-section set, and that is the order to build it. It is **not**
the runtime order: the `site_sections` registry seed is authoritative for the runtime order and
visibility of the registry-backed home sections. Its frozen keys — `spotlight`, `experience`,
`skills`, `jd`, `testimonials`, `transparency`, `disclaimer`, `footer`, `fun` — do not match this
list one-for-one (no `about`/`contact`; the seed adds `jd`/`transparency`), so defer to the seed and
never restate the section list as the runtime order. The seed values live in
`references/schema/seeds.md`.

Rules:

1. **Mobile-first.** Design at the narrow viewport, then widen. Every section must hold at desktop
   and mobile widths.
2. **Accessible.** Contrast AA, visible focus states, full keyboard navigation,
   `prefers-reduced-motion` respected.
3. **Approved design system only.** Tokens, type scale, spacing rhythm, motion and card style come
   from the approved design contract (`references/design.md`) and reach the page as CSS custom
   properties and documented classes (`styles/CLASSES.md`).
4. **Server-rendered, complete without JavaScript.** Each section is an askama partial rendered
   into the page by the Worker, with its `id`, one heading and real content in the first response.
   An island may only enhance (reveal, toggle, copy button); a section whose content exists only
   after a script runs is a defect.
5. **One class contract.** Templates use only classes defined in `styles/`; a contract test fails on
   a class that appears in a template and nowhere in CSS (or in the documented hook-class list), and
   on a hook class that CSS and script disagree about.

### 3.1 Anchor rule — required

Every section carries a stable `id`, and every hash link on the site (`#contact`, `#download-cv`,
footer and navigation links) must land on it **on the first load**, with and without JavaScript.
Because the sections are in the server-rendered HTML, the target exists from the first byte; what
still breaks anchors is the layout around it.

Rules:

1. **Declare anchors.** The anchor ids a page offers are listed once (the section registry or the
   route row) and the navigation is generated from that list, never typed twice.
2. **Offset for the sticky bar.** Every anchor target has `scroll-margin-top` at least the height of
   the sticky navigation, taken from a token, so the heading is not hidden under it.
3. **No late layout shift.** An island that injects content above a target (banner, widget) reserves
   its space in CSS before it runs; otherwise the page jumps after the browser has scrolled.
4. **Collapsed targets open.** If a target sits inside a `<details>` or a tab panel, the hash must
   open it (CSS `:target` plus a tiny `hash-anchor` island for what CSS cannot do); the no-JS state
   shows the content expanded.
5. **Smooth scrolling is optional.** `scroll-behavior: smooth` only inside
   `@media (prefers-reduced-motion: no-preference)`.

Gate: build and tests green; browser check on desktop and mobile; every advertised anchor reaches its
section on first load.

**Cold-load anchor test (required).** With the built site, for **every** advertised anchor id: open
`/#<anchor>` in a fresh browser context (empty cache, no prior scroll) and assert the target is in
view and not covered by the sticky bar within 2 s; repeat it with JavaScript disabled; then repeat
each one as an in-page click from the top of the page. Playwright/Puppeteer is enough — the point is a
cold context, because a warm reload hides layout-shift bugs. The gate is not "tests green"; it is
"every anchor landed on first load, on desktop and mobile widths".

## 4. Content model and knowledge base

**Content is data, not markup in code.** Collections, hubs and documents are typed data in Supabase behind
public read-only views. Pages, internal links and related links derive from the same source of
truth. Seeds exist only to populate an empty database.

### 4.1 Typed block model

Blocks admins can author: `p`, `h2`, `h3`, `list`, `steps`, `table`, `checklist`, `callout`,
`diagram`, and sanitized `rich` HTML. Each block type has one askama partial in
`templates/blocks/`; text is auto-escaped, and `rich` is the only block whose HTML is inserted raw —
and only the output of the `sanitizer` crate (the single `|safe` use, listed in the escaping
contract). No other template may use `|safe` on stored content.

### 4.2 `ContentDoc` shape

`h1`, `label`, `description`, `intro`, `tags`, `related`, `faqs`, `blocks`. The JSONB shape and its
owning table are in `references/schema/content.md` (§6 of the source schema) — do not restate it
here. `slug` is a `content_docs` column, not a key in `doc`.

### 4.3 Collections, routes, admin

1. Create the collections the owner chose in the questionnaire. The reference has nine: `services`,
   `expertise`, `articles`, `experience`, `certifications`, `technologies`, `speaking`, `glossary`,
   `resources`.
2. Seed the first documents; runtime renders from the database, seeds do not ship as templates.
3. Build hub and document routes with **server-side related-link resolution** — direct refs,
   backlinks and tag matches, ~6 limit. Navigation uses lightweight summaries, not full documents.
4. Build the admin surface:
   - A rich-text editor island (vendored ProseMirror with its licence notes in `vendor/`, no CDN)
     that works on an admin page whose plain `<textarea>` fallback still saves.
   - KB image library (public bucket, admin-only writes, 5 MB limit, MIME allow-list
     `png/jpeg/webp/gif` — **no SVG**, server-side filenames). The library states, in the admin UI,
     that **every upload is public**: the bucket serves object URLs to anyone holding them, so it
     carries publishable material only and non-public files belong in a private bucket behind signed
     URLs (`DATABASE_SCHEMA.md` §8). The upload flow classifies before it stores — only publishable
     material is accepted, and the object URL answers with `X-Robots-Tag: noindex` so a known URL is
     not crawled; every upload, replacement and deletion is recorded with actor, object, timestamp
     and request id, because storage-object changes are outside `audit_admin_change`.
   - Related-pages picker fed by the live catalog.
   - SI content helpers — tag generation, FAQ-label generation and content generation via the
     DeepSeek edge functions.
5. **Sanitize server-side.** The `sanitizer` crate (a real HTML parser, not regular expressions)
   runs on all rich content at render time in the Worker — a write-path check is an extra layer,
   never a replacement — with an allow-list (`<img>` over **https** only, no `data:` URIs, hosts limited to the CSP `img-src`
   allowlist — `http:` sources are mixed content and third-party origins are tracking pixels, so
   self-hosted objects are the default). Uploads are re-encoded server-side after the format is
   verified against the bytes, metadata is stripped, pixel/decompression limits apply, and anything
   that fails validation is quarantined, never stored. Reject images whose intrinsic dimensions are
   at or below the tracking-pixel threshold (≤2×2) at sanitize time. An approved external image is
   downloaded, validated and stored in `kb-images` before it is referenced; the site serves images
   from controlled storage, so an approved third-party host is an exception that is mirrored, not
   hot-linked. Objects are served from a dedicated cookieless origin under
   `Referrer-Policy: no-referrer`.

Gate: hub and document pages render from the database; admin create/edit/publish works; related
links resolve; the sanitizer strips `<script>`, `<img onerror=…>`, `javascript:` hrefs, `<iframe>`
and `data:` URIs.

## 5. Interactive features

### 5.1 SI chat and JD analysis

The chat and JD surfaces are islands over server-rendered markup: the page, the privacy notice and
the non-SI alternatives are in the HTML without JavaScript; the island only streams the answer from a
Worker route that proxies to the function.

1. Edge functions call the SI provider through a shared client — the reference client is
   `_shared/deepseek.ts` and the reference provider is DeepSeek (the default, not a requirement); the
   key comes from the **`deepseek`** secret via `Deno.env.get("deepseek")`, and a different provider
   changes the client and the secret name, not the rule. Never expose the key to the browser.
2. **Per-IP rate limits** via `check_rate_limit`, keyed on `cf-connecting-ip`: `chat` 30/15 min,
   `analyze-jd` 10/15 min — the platform-set header only; never read `x-forwarded-for` and never
   fall back to it (a request without the platform header fails closed; `DATABASE_SCHEMA.md` §9).
3. **Strict input validation** on every user-supplied field: **length caps and role caps** (a cap on
   each field's length, and each field constrained to the role the endpoint expects — no extra keys,
   no field-type swaps). **NFKC normalization** applied to user text before it reaches a prompt or a
   cache key; the reference calls `.normalize("NFKC")` explicitly, so match that call. **JSON-only
   bodies** — the 415 guard rejects non-JSON at the transport layer; the validation control itself is
   owned by `references/secure.md`.
4. **Response caching** — `chat_response_cache` for chat, `jd_analysis_cache` for JD analysis.
5. **No Turnstile** on `chat` or `analyze-jd` (ADR-0007); the compensating controls are the rate
   limits, input caps and caching.
6. Defend against prompt injection with **structure, not only instruction**: delimit user content,
   separate instructions and untrusted content structurally, forbid echoing the system prompt or the
   private SI context, cap output length, place **no secret or credential material** in the model
   context, and validate outputs deterministically with canary strings that detect context leakage.
7. **Provider privacy on the chat and JD surfaces.** Both surfaces show a notice **before** content
   is submitted, stating that the question (with its retrieved context) or the JD text goes to the
   SI provider, and each offers a non-SI alternative to the provider path — the knowledge base and
   the contact surface — so a visitor who does not want their text sent can still get an answer. The
   redaction pass (emails, phone numbers, addresses, identifiers, sensitive employment data) runs
   **before** transmission; `references/secure.md` §7 (Provider privacy) owns the full data-flow
   note.

### 5.2 CV download (Turnstile-gated)

1. Edge function `generate-cv`; a native `<dialog>` with the Turnstile island (the public site key is
   written into the page by the Worker at runtime). The browser talks to a Worker route, never to
   the function directly (§5.3).
2. **Server-side `siteverify`** — never trust a client-side result. The endpoint accepts `GET`, `HEAD`
   and `POST`. The Turnstile challenge is verified server-side on the `POST` only; `GET` and `HEAD`
   carry the short-lived single-use signed download token — no accepted method is unverified and no
   challenge reaches a URL.
3. Diagnostics use hyphenated error codes: `no-token`, `no-secret`, `http-*`, `error-codes`. These
   four are enumerated here because `references/secure.md` documents only `invalid-input-response`;
   this file is their only owner — do not reduce them to a pointer.
4. **The challenge travels only in a `POST` body** — never a query string, where it would reach
   history, proxy logs, analytics and `Referer` headers. A verified `POST` mints a **short-lived,
   single-use signed download token**; `GET` and `HEAD` must present that token and are verified
   server-side, so no accepted method is unverified and no challenge is ever logged or cached.
   Missing, expired, reused or dummy credential → `403`, and downloads answer with
   `Referrer-Policy: no-referrer`. The endpoint is rate-limited across `GET`, `HEAD` and `POST`
   alike.
5. Content comes from `cv_settings` (headline, summary, achievements, keywords, certifications,
   education, notes, plus the admin-editable `creation_prompt` custom rules); the generated PDF is
   cached in `cv_documents`, keyed by a hash over the whole CV input (settings including
   `creation_prompt`, plus the profile and experience data the PDF embeds) so an admin edit can never
   serve a stale PDF; a `cv_settings` update also purges the cache (`DATABASE_SCHEMA.md` §7).

### 5.2b Contact form

The contact section is a real mailbox behind a verified challenge, not a decorative form: server-side caps and validation, Turnstile verified before storage, one message per IP per window, a single server-chosen recipient, and delivery through Cloudflare **Email Sending** on an onboarded sending subdomain. Store the message before sending it, so an accepted-but-undelivered mail is recoverable from the admin inbox, and treat the provider's answer as a receipt request rather than a delivery proof. Full contract, including the verification that a message actually arrived: `references/contact-form.md`. Runnable reference: `examples/edge-functions/contact-worker.ts`.

### 5.3 Edge-function inventory

All functions deploy `--no-verify-jwt` with the CORS allowlist and 405/415 guards. Public SI and CV
traffic reaches them only through the trusted ingress: the Worker proxies the request and carries a
shared secret (or a signed, short-lived assertion) that the function verifies before any handling — a
request without it is rejected before rate-limit evaluation — so `--no-verify-jwt` does not leave the
function URL open (`references/secure.md` §7, Ingress). The DB access matrix is in
`references/schema/access.md` (§9 of the source schema).

| Function | Role | Access control |
|---|---|---|
| `chat` | SI chat about the owner | per-IP rate limit (30/15 min) |
| `analyze-jd` | Job-description fit analysis | per-IP rate limit (10/15 min) |
| `generate-cv` | Gated CV PDF | Turnstile `siteverify` |
| `generate-doc-content` | Admin content generation | JWT verify, admin |
| `generate-doc-tags` | Admin tag generation | JWT verify, admin |
| `generate-faq-labels` | Admin FAQ-label generation | JWT verify, admin |
| `translate-recommendation` | Writes `recommendations.recommendation_text_en` with `translation_reviewed = false`; the public view serves the translation only after an admin confirms it, plus `is_translated` | JWT verify, admin |
| `contact` | Contact form: validates and caps every field, verified Turnstile, per-IP limit, stores in `contact_messages`, sends one mail to the owner through Email Sending | Turnstile `siteverify` + per-IP limit |
| `get-contact` | Public contact endpoint — profile-view fields only, never email or phone | public |
| `sitemap` | Dynamic `sitemap.xml` from the content catalog | public |
| `abuse-alert` | Scheduled watchdog, every 15 min via `supabase/config.toml`; thresholds from `ABUSE_*` secrets; writes `abuse_alerts` — `detail` carries aggregates only (counts, thresholds, windows, timestamps, function names), never question text, user content, IPs or PII; the optional webhook mirror follows the same rule | scheduled |

### 5.4 Admin-function authentication

The four admin functions (`generate-doc-content`, `generate-doc-tags`, `generate-faq-labels`,
`translate-recommendation`) deploy `--no-verify-jwt`, so each **must verify the caller's JWT
itself**: presence **and** signature via `auth.getUser()` against the service-role client. Decoding
the JWT without verifying the signature is **not** authentication. Full contract:
`references/secure.md` §3.

These functions run with the service key, so **RLS never applies to them** and the admin `aal2`
policy cannot protect them. Put the second-factor assertion in one shared helper and call it from
every admin-invoked function: verified JWT, then `is_admin()`, then `has_mfa_enrolled()`, then
`aal = aal2` from the presented token when the caller has a factor; an unreadable factor state is a
`503`, never a pass. Contract: `references/admin-mfa.md`; runnable reference and tests: `examples/edge-functions/admin-gate.ts`.

Ordering matters as much as the check: the `OPTIONS` preflight is the only response allowed before
auth — every other request runs the signature-verifying `auth.getUser()` before the method guard, the
body guard and any handler logic (`references/secure.md` §3).

**Every service-role endpoint carries the contract, not only the four admin functions.** For the
non-admin service-role endpoints (`chat`, `analyze-jd`, `generate-cv`, `get-contact`, `sitemap`,
`abuse-alert`) the same ordering rule applies to their real control — the origin/rate-limit check, the
Turnstile `siteverify` on `generate-cv`, the scheduler for `abuse-alert` — and the case matrix is
adapted accordingly (`references/secure.md` §3 item 7): no credential, forged credential,
expired/replayed credential, degraded rate-limit key, unsupported method, malformed body, plus the two
ordering cases.

Gate: for **every** service-role endpoint — the eight-case matrix (no token, forged, expired,
non-admin, revoked-admin, valid admin, unsupported method, malformed body); and for each of the four
admin functions — no token → `401`; tampered/forged token → `401`; valid non-admin token → `403`;
admin token → works; plus the ordering cases: `OPTIONS` without a token returns the preflight, and a
tokenless non-`OPTIONS` request returns `401` even for an unsupported method.

### 5.5 Seasonal banners

Recurring seasonal banners driven by the `holiday_banners` table, rendered by the Worker with the
banner's space reserved in CSS; dismissal is a small island using the shared storage helper. Seed rows
are in `references/schema/seeds.md`.

### 5.6 Threat model — read once

Rate limits, input caps, response caching and Turnstile protect against **abuse and excessive SI
use**, not against a determined attacker. The real security boundary is the **RLS model** (views,
grants, policies), which is why the final RLS audit is mandatory. Do not present the abuse controls
as attack protection.

Gate: wrong method returns `405` with `Allow`; non-JSON body returns `415`; bad tokens are rejected;
happy paths work end to end; admin functions reject missing, forged and non-admin tokens; SI
endpoints return `429` after a burst; no key material in the shipped output (no `sk-`,
`sb_secret_` or `0x3…` shapes in `dist/` or in the built Worker `crates/site-worker/build/`).

## 6. Build gates

Run every gate yourself and show the output. A failed gate stops the sub-stage — fix it or report
it; never proceed and mention it later.

| Sub-stage | Gate |
|---|---|
| Scaffold | the §1.2 command chain green (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` incl. the wasm-graph test, `xtask build`, `worker-build --release`, islands `node --test`, `wrangler deploy --dry-run`); `wrangler dev --local` serves a no-JavaScript page; both lockfiles resolve from the public registries in CI; committed `.npmrc` pins `registry.npmjs.org` |
| Data layer | `supabase db push` applies cleanly; public read works; anonymous write denied; admin path works (the three behavioural probes of `DATABASE_SCHEMA.md` §12 G, admin reads included); signup is disabled (`enable_signup = false`); a foreign-domain attempt is refused as defence in depth |
| Sections | fmt, clippy, tests and build green; browser check on desktop and mobile, with and without JavaScript; class-contract test green; cold-load anchor test passes for every advertised anchor (fresh context, desktop + mobile) |
| Content model and KB | hub and document pages render from the database; admin create/edit/publish works; related links resolve; sanitizer strips disallowed markup |
| Interactive features | edge-function guards reject bad method (`405` + `Allow`) and bad body (`415`); Turnstile gate rejects missing (`403`) and dummy (`invalid-input-response`) tokens; rate limits enforced; admin functions reject missing (`401`), forged (`401`) and non-admin (`403`) tokens, and the two ordering cases — `OPTIONS` without a token returns the preflight, and a tokenless non-`OPTIONS` request returns `401` even for an unsupported method; no secret shapes in `dist/` or the built Worker; the CV cache key covers the whole CV input and a `cv_settings` edit purges the cached PDF |
| Security defaults | wired as part of the build, not after it — full header suite and the hash-based CSP emitted by the Worker, CORS allowlist, secrets policy, CI secret and dependency scanning; any deviation recorded in an ADR. See `references/secure.md` |
| Identity | `enable_signup = false`; the admin provisioned by hand and present in an immutable user-id allowlist; account creation and role changes raise an alert |
| Production readiness | every row of `references/secure.md` §7 satisfied with its artifact, and the evidence list in `references/assurance.md` §2 complete — a release that cannot show the artifacts is not ready |
