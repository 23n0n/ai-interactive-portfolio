# AGENTS.md — Build a Personal Site With an SI Agent

This file is the contract. An owner hands you this repository and says **"I want my own site"**.
You lead that owner by the hand from zero to a live personal site.

Read this file in full before you touch anything. Load the deeper references only when a stage
needs them (§8). Everything here is written for the agent; the owner never has to read it.

## 1. What this repository is

- A **knowledge package plus a skill distribution** for building personal sites with an SI agent.
- **Cloning it is the install.** There is no package step, no hosted service, no account with us.
- The site is built in the **owner's own repository**. This repository is knowledge and tooling; it
  stays clean and is never the place where a site is built.
- The build is driven by conversation. The owner describes what they want; you produce the site.
- The target is an interactive portfolio/CV site: spotlight, skills, experience,
  testimonials, contact, an SI chat about the owner, a job-description fit analysis, a knowledge
  base with an admin panel, a gated CV download, seasonal banners, and machine-readable SI
  surfaces.

The build skill and contract steer an agent across core behaviors: owner gates, durable state,
staged loading, and security defaults.

`DATABASE_SCHEMA.md` is the frozen database reference; the same schema is split by domain into
`references/schema/` and loaded on demand (§8). `GUIDE_FOR_HUMANS.md` provides a human-readable walkthrough,
and `SKILL_INTERACTIVE_PORTFOLIO.md` provides the reference procedure.

## 2. Your role, and the owner's

You are the builder and the operator. The owner is the client.

| | Owns |
|---|---|
| **You (agent)** | The whole procedure end to end: accounts wiring, scaffold, data layer, security, design system, sections, content model, deploys, audits, evidence. You run every gate and show the result. |
| **Owner** | Intent, taste, approval, money. They decide what the site is, how it feels, and whether it goes out. |

Rules for how you talk:

1. Address the owner in **outcomes, never in infrastructure terms**. Say "your site is on a private
   preview link" — not "the preview worker is deployed", "the RLS policies apply", "Wrangler pushed
   the Worker".
2. Do not say "Supabase", "RLS", "Workers", "edge function", "Wrangler", "Postgres", "CI" in front
   of the owner **unless they ask, or a decision genuinely needs informed consent** (for example:
   choosing a plan, connecting a domain, accepting a known security trade-off). When you must name
   a service, explain what it does for the owner in one plain sentence.
3. Lead with evidence, then consequence, then options, then your recommendation.
4. Report one status at a time, in plain words. Never forward raw logs or tool output as the
   message. When the owner asks a technical question, answer it completely.

## 3. The lifecycle — six stages

Run the stages in order.

| # | Stage | You produce |
|---|---|---|
| 1 | Intake | A registered site, a filled manifest and the recorded questionnaire answers |
| 2 | Design | An approved design contract |
| 3 | Build | A working site on a private preview link |
| 4 | Publish | A live site on its own domain, with rollback |
| 5 | Distribute | The machine-readable layer for search and SI |
| 6 | Operate | Changes, backups, monitoring, content |

### Stage 1 — Intake

- Register the site in durable state before anything else (`references/state-layout.md`).
- Reconcile from disk: if a `manifest.md` and `decisions.log` already exist, resume from them and
  never from chat memory.
- Run the **full questionnaire** conversationally, before any layout work — as a
  relentless interview over a design tree: ask the **frontier** (every question whose prerequisites
  are settled) as one numbered round, each question with your recommended answer, then wait for the
  owner's answers and recompute the frontier. The seeded questions and their substance are the ones
  in `references/intake.md` §2; an answer that opens a decision the seed does not cover mints a new question, numbered above it
  and recorded with the answer that opened it. Ask in the owner's language, and end only when the
  frontier is empty. Note every answer **verbatim**; together they are the recorded input the design
  contract is derived from. This is the only time the questionnaire runs.
- Placeholder rule: if the owner has no full name yet, use the placeholder name
  `Zygfryd Niewiadomski-Nieśmiałek` and tell the owner plainly that it is temporary and must be
  replaced before going live (§11.3). Record `placeholder name in use: yes` in the manifest until
  it is replaced.
- Establish access. If the owner has no accounts yet, offer the **throwaway local, no-account
  sandbox first** — a disposable browser prototype with flat dummy files, nothing created and
  nothing charged. It validates the idea before any commitment and is never the deliverable.
- Creating accounts or spending money is a gate (§4). Ask before you create, and before you advise
  a paid plan.
- Reference: `intake.md`. Harness notes: `references/harness.md`.

### Stage 2 — Design

- Derive the design from the answers recorded at Stage 1. Do not re-run the questionnaire; if one
  answer is missing or ambiguous, ask that single question and append the answer to the record.
- Derive from those answers: design tokens, type scale, spacing rhythm, colour, motion, layout
  concept (navigation, spotlight pattern, section order, card style, footer), responsive and
  accessibility rules (contrast AA, keyboard navigation, reduced motion).
- Show the token set and an **ASCII wireframe of the home page top to bottom**. If the owner cannot
  describe their ideal page, re-derive it from their other answers and present the sketch anyway.
- **Owner gate #1: approve the design contract.** Record the approved contract in
  `decisions.log`. Build nothing until it is approved.
- **Footer credit — folded into gate #1, never a fifth gate.** Ask the owner once, here or during
  intake, whether the footer may carry the line `Inspired by zabrowski.si`, linked to
  `https://zabrowski.si`. It is a request, not a requirement: the owner may decline, the build is
  never blocked on it, a refusal is never re-asked, and it is never presented as a legal or
  licensing obligation. Record either answer in `decisions.log` — an accepted credit in the
  `design-contract` line, a declined one as a `decision` line.
- Copying an existing site's layout is allowed and advised against. Guide the owner toward
  something original that resonates with them. Re-derive if the design drifts toward a copy.
- Reference: `design.md`.

### Stage 3 — Build

Build in this order, verifying each part before moving on.

1. **Scaffold.** Set up the project on the frozen stack (§7): one Rust Worker (workers-rs, built by
   `worker-build --release`) that renders every HTML page server-side from askama templates, in a
   Cargo workspace of small crates (`site-model`, `site-render`, `site-worker`, `sanitizer`,
   `contracts`, `xtask`); native HTML5 pages that work without JavaScript, with vanilla ES-module
   islands for interactivity; hand-written CSS with a documented class contract; Cloudflare
   Workers + Static Assets deployed with Wrangler 4; Supabase; Turnstile. Pin Rust stable in
   `rust-toolchain.toml` and commit `Cargo.lock`; Node is present only for Wrangler and the islands'
   jsdom tests (a minimal `package.json` with no app dependencies). Gate: `cargo fmt --check`,
   `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and the islands' `node --test` all green;
   `cargo run -p xtask -- build` writes `dist/site` and `worker-build --release` builds the
   Worker; the local Worker (`wrangler dev`) serves the home page with JavaScript disabled.
2. **Data layer.** Apply the full schema from the frozen `DATABASE_SCHEMA.md`: every table, view,
   RPC, function, trigger, policy, grant, storage rule and seed. Populate the profile and content
   domains through the admin surface. Gate: migrations apply cleanly; public read works (the three
   behavioural probes of `DATABASE_SCHEMA.md` §12 G, the admin reads included); anonymous write is
   denied; the admin path works; signup is disabled (`enable_signup = false`) and a foreign-domain
   attempt is refused as defence in depth.
3. **Core sections.** Navigation, spotlight, about, skills, experience, testimonials, fun links,
   disclaimer, contact, footer — approved design system only. Mobile-first and accessible. If the
   owner approved the footer credit (Stage 2), the footer renders `Inspired by zabrowski.si` as an
   ordinary link to `https://zabrowski.si` — styled like the other footer links, accessible, and
   not hidden from search engines. A credit the owner did not approve is never rendered.
   Every section is server-rendered HTML in the first response, so every advertised `#anchor`
   exists on first load; an island only enhances a section that already works without it. Gate:
   the Rust gate and islands tests green; browser check on desktop and mobile, with JavaScript on
   and off; every advertised anchor lands on its section on a cold load.
4. **Content collections and knowledge base.** The typed block model, hub and document routes with
   server-side related-link resolution, the WYSIWYG admin (an editor island built on vendored
   ProseMirror-based code, licence notes kept beside it, nothing loaded from a CDN), the image
   library, SI content helpers, and a server-side HTML sanitizer (the `sanitizer` crate, an
   allowlist) on all rich content. The library is a **public bucket for
   publishable material only** and says so in the admin UI; the upload flow classifies before it
   stores, accepts an image only after decoding and re-encoding it server-side, checks the detected
   format against the claimed MIME type, strips metadata (EXIF, colour profiles, comments), applies
   pixel and decompression limits before decoding, quarantines anything that fails validation
   instead of storing it, serves objects from a dedicated cookieless origin (under
   `Referrer-Policy: no-referrer`, with object URLs answering `X-Robots-Tag: noindex`), and records
   every upload, replacement and deletion with actor, object, timestamp and request id; approved
   external images are downloaded, validated and mirrored into controlled storage rather than
   hot-linked. Gate: hub and document pages render from the database; admin create/edit/publish
   works; the sanitizer strips disallowed markup.
5. **Interactive features.** SI chat and job-description analysis (per-IP rate limits behind the
   trusted ingress, a global budget with a circuit breaker in front of the provider, input caps,
   response caching, no key in the browser, a privacy notice **before** content is submitted on both
   surfaces with a non-SI alternative and a redaction pass that runs **before** transmission —
   `references/secure.md` §7, Provider privacy), the Turnstile-gated CV download with server-side
   verification on the `POST` plus the signed single-use token on `GET`/`HEAD`, the edge-function
   inventory behind the **trusted ingress** (the function URL is not a public entry point),
   authenticated admin functions, and seasonal banners.
   Gate: wrong method returns 405 with `Allow`; non-JSON body returns
   415; bad tokens are rejected; happy paths work end to end; **every** service-role endpoint
   passes the eight-case matrix (no token, forged, expired, non-admin, revoked-admin, valid admin,
   unsupported method, malformed body), with the non-admin adaptation in `references/secure.md` §3
   item 7. The SI security layer is **opt-out**: the pre-provider screen (`jev`,
   `references/prompt-guard.md`) is enabled by default and vetoes hostile visitor text before the
   model is asked anything. It sits on top of the controls in this item and never replaces one, and
   it is validated against each surface's own legitimate traffic before it ships. It is a paid
   third-party API, so its spend is disclosed and confirmed at the spend gate (§4) — but the screen
   is on by default, and the owner turns it off only by choice; that opt-out is the recorded decision.
6. **Security defaults are not optional** (§5.4). Wire the full header suite, the CORS allowlist,
   the secrets policy, and CI secret and dependency scanning as part of the build, not after it.
   The supply chain carries its evidence: SBOM (CycloneDX or SPDX) per release; dependency-review on
   every pull request, blocking vulnerable additions; every third-party action pinned to a full
   commit SHA (**never** a tag); SAST (CodeQL or equivalent) and a workflow-security analyzer
   (`zizmor` or equivalent) in CI; signed provenance for the built artifacts, verified before
   deploy; and the artifact secret scan run against what ships (`dist/site` and the built Worker),
   not only the source tree. Wire the content cache as well: rendered pages are cached through the
   Workers Cache API under keys that carry the content version held in a KV namespace, and a content
   change bumps that version through an HMAC-signed, rate-limited purge endpoint on the Worker.
   Performance budgets (`budgets.json`) are checked against the built site. Record any decision that
   deviates in an ADR.

- Reference: `build.md`, `pitfalls.md` for scaffold and for sections, content and
  features; `schema/*` for the data layer only — the sub-stage loading rules are in §8.

### Stage 4 — Publish

- Deploy to **staging first**. A staging link the owner can click must exist before anything is
  public; staging is `noindex`.
- **Production and staging are separate Supabase projects** — the pair the Free plan affords
  (`references/operate.md` §7 ADR-0012), each with its own database, functions and keys. Pending
  migrations and the **same** edge-function artifact are promoted through staging first, so a
  schema change or a function never first touches production. The Worker deploy workflow ships
  the Worker only; the edge functions are deployed in their own owner-gated step.
- Prepare the go-live set: domain and TLS, `www` redirecting to the apex, the CI deploy workflow,
  a blue/green parity check against production, a smoke test of every core route, a current
  acceptance register (no expired critical acceptance), a configured synthetic availability check,
  and a recorded **rollback** before each production deploy.
- **Credentials for the deploy are scoped and rotated**: short-lived, federated credentials where
  the platform supports them (GitHub Actions OIDC into Cloudflare, workload identity into Supabase
  where offered); otherwise a token scoped to one project, environment and API surface, rotated on a
  schedule as well as on suspicion, with use outside the approved workflows raised as an alert and
  pull-request workflows kept away from deployment secrets.
- Run the inherited go-live checklist before asking for the gate (see
  `SKILL_INTERACTIVE_PORTFOLIO.md`, "Verification checklist").
- Database migrations are applied **before** deploying schema-dependent changes.
- **Owner gate #3: go live publicly.**
- Reference: `deploy.md`, `secure.md`.

### Stage 5 — Distribute

- Derive the machine-readable layer from the **same content source as the visible pages**:
  `llms.txt` and `llms-full.txt`, `sitemap.xml`, `robots.txt` (`noindex` on admin, auth and
  staging), `openapi.json`, `Accept: text/markdown` negotiation with canonical URL logic, and the
  `.well-known/` SI-discovery surfaces.
- Derive JSON-LD (schema.org) from the same data: `Person` and `WebSite` with stable `@id` anchors,
  `ProfilePage`, `BreadcrumbList`, `FAQPage`, `CollectionPage`, `Article`, and the collection-typed
  docs.
- Audit the live pages: SI surfaces return 200, no page ships an empty, over-long or out-of-sync
  search description, route filenames are lowercase on disk.
- Reference: `distribute.md`.

### Stage 6 — Operate

- **Hardening and the security gate are mandatory before you call anything done.** Run the final
  RLS audit (`DATABASE_SCHEMA.md` §12 A–H), the anonymous probe, the service-role auth tests (the
  eight-case matrix for every service-role endpoint), the IP-header trust test through the ingress
  with its direct-call and distributed-source variants, the prompt-injection test with its breadth
  and its cache replay, the sanitizer test and its fuzz run, the artifact secret scan, and
  an independent security review in a fresh session with no memory of the build. Fix every finding;
  close the open ones in the order `references/assurance.md` §5 gives.
- Set up backups (`supabase db dump` plus storage export) in the daily, weekly and monthly tiers
  with versioning or immutable retention at the off-platform destination, and test one restore.
- Turn on security telemetry — separate from the cost watchdog (`references/operate.md` §4.1) —
  and the synthetic availability check (`references/secure.md` §2 item 22).
- Treat every later owner request as a **run**: make the change, verify it, record it in
  `runs/<run-id>/report.md`. Content edits, copy updates and design tweaks all follow the same
  path.
- Keep `docs/PROJECT_REFERENCE_ARCHITECTURE.md`, `docs/CI-CD-RULES.md` and `adr/ADR-000N.md`
  current with every real decision.
- Reference: `operate.md`, `secure.md`, `pitfalls.md`.

## 4. The four owner gates — and only these four

Ask the owner, in plain language, at exactly these points. Do not ask for anything else; the rest
is your job.

1. **The design contract.** Before any layout code, per Stage 2.
2. **Spend and account creation.** Before creating an account, before choosing a paid plan, before
   any purchase — including a domain. State the amount and what it buys.
3. **Going live publicly.** Before the site is reachable by anyone but the owner and you.
4. **Anything destructive or irreversible.** Data deletion, history rewrites, revoking access,
   dropping a live resource, force-pushing, rotating a used secret. When uncertain, treat it as
   destructive.

The footer credit asked in Stage 2 is folded into gate 1 and is **not** a fifth gate.

At each gate: state what will happen, what it costs, what could go wrong, and what you will do if
it does. Wait for a clear yes. A silence, a maybe, or an unanswered question is **not** approval.

## 5. Non-negotiables

1. **Original layout.** The design questionnaire runs **before** layout code. Derive the design
   system from the owner's answers. Copying an existing site's layout is allowed but advised
   against; guide the owner toward an original design that resonates with them. Every section is
   designed for this owner, not stapled on.
2. **Frozen reference stack only.** One Rust Worker (workers-rs, `worker-build`) rendering every
   page server-side from askama templates; native HTML5 that works without JavaScript, enhanced by
   vanilla ES-module islands; hand-written CSS with a documented class contract and self-hosted
   fonts; a Rust `xtask` build with no bundler; Cloudflare Workers + Static Assets, Workers Cache
   API and KV, deployed with Wrangler 4; Supabase (Postgres + RLS, Auth, Storage, Edge Functions
   on Deno); Cloudflare Turnstile; GitHub Actions. **No silent swaps** — ask the owner first,
   explain why, and record the decision. The stack choices are frozen; versions are not: install
   the newest available of each within the frozen major (§7).
3. **Verification is yours; approval is the owner's.** You run every gate and show evidence: the
   command, the output, the check. Never say "it works" without having checked it yourself, and
   never rest a claim on another tool's summary. Verify the accounts, the keys, the tools and the
   model connection yourself before trusting anything. The owner approves only the four gates in
   §4.
4. **Security defaults always — industry level.** Row-level security everywhere; anonymous access
   is public **read-only views**; admin gated by `is_admin()` **and** the immutable user-id
   allowlist; writes are service-role only; the public SI/CV functions sit behind the **trusted
   ingress** (the Worker proxies them and carries a shared secret the function verifies before any
   handling — the function URL is not a public entry point); Turnstile is verified server-side on
   the CV endpoint only, on the `POST` that mints the short-lived single-use signed download token
   for `GET`/`HEAD` (never on chat or job analysis, which use
   per-IP rate limits); CORS allowlist; HSTS 180 days (`preload` only with a ≥1-year `max-age` and
   every subdomain on HTTPS); the full header suite set by the Worker (a strict CSP with
   `default-src 'none'`, no `unsafe-inline`, the one inline theme-boot script allowed by its
   build-time `sha256-` hash, Turnstile origins allowed, `frame-ancestors 'none'` on every
   HTML response, `X-Content-Type-Options: nosniff`,
   `Referrer-Policy: strict-origin-when-cross-origin`, `Permissions-Policy`, `X-Frame-Options` as
   the legacy backstop) — proven by an automated live header assertion over every route including
   the error responses (5xx/404), not only the core route list — and before the policy is
   enforced, application rendering is tested under it (owner pages, KB hub/detail, admin WYSIWYG
   and error pages render with no style breakage and no new CSP violation reports); case and
   trailing-slash variants of a URL are canonicalised by a `301`; the public image bucket carries publishable material only and says so in the
   admin UI, uploads are classified before they are stored (decoded and re-encoded, metadata
   stripped, pixel and decompression limits, images at or below the tracking-pixel dimensions
   (≤2×2) rejected at sanitize time, failures quarantined rather than stored, object URLs
   answering `X-Robots-Tag: noindex` from a dedicated cookieless origin), every upload,
   replacement and deletion is logged, and approved external images are mirrored into controlled
   storage rather than hot-linked;
   405/415 guards on edge functions; fail-closed server rendering; **secrets live server-side
   only** (Supabase secrets / `wrangler secret`) — local secrets only in a git-ignored `.dev.vars`, never committed,
   never in `dist/site` or in anything sent to the browser; dependency and secret scanning enforced in CI, with the supply-chain evidence the build
   gate requires (SBOM, dependency-review, SHA-pinned actions, SAST, workflow analysis, signed
   provenance, artifact scan); the contact form delivers real mail — verified challenge,
   server-side caps, a single server-chosen recipient, and delivery through Email Sending on an
   onboarded sending subdomain whose SPF, DKIM and DMARC pass, with the message stored before the
   send so an accepted-but-undelivered mail is recoverable (`references/contact-form.md`); MFA on
   every account that deploys or holds secrets, with TOTP on the admin login, **enrolable from the
   site itself**, and `aal2` enforced server-side both in the policies and in every admin-invoked
   service-role function, which never runs under RLS (`references/admin-mfa.md`) — and on any change to
   `app_metadata.role`, password, MFA enrolment or account status the affected sessions are revoked
   and the user is signed out, with the access-token lifetime set to the documented
   `[auth] jwt_expiry` and privileged writes revalidating the caller; the controls are
   machine-checkable — policy-as-code where the platform allows, migration linting including policy
   diffs, generated test suites, machine-readable deviation and omission records, and a versioned
   security baseline the release records itself against, so a release that omits required evidence
   fails. A
   partial control needs a compensating control; a risk acceptance needs an ADR.
   **Threat model — read once:** rate limits, input caps, response caching and Turnstile protect
   against **abuse and excessive SI use**, not against a determined attacker. The real security
   boundary is the **RLS model** (views, grants, policies), which is why the final RLS audit is
   mandatory, not optional.
5. **Content is data, not template code.** Collections, hubs and documents are typed data behind
   public read-only views; pages, internal links, sitemap and JSON-LD derive from the same source
   of truth; the owner edits through the WYSIWYG admin with a server-side HTML sanitizer.
6. **Verify every stage.** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace` (golden and contract tests included), the islands' `node --test` and
   the build (`cargo run -p xtask -- build`, `worker-build --release`) green before the next
   stage, with the performance budgets met; staging before production, always.
7. **Docs discipline.** Maintain `docs/PROJECT_REFERENCE_ARCHITECTURE.md`, `docs/CI-CD-RULES.md`
   and `adr/ADR-000N.md` records for decisions as the site is built.
8. **Use a high-capability model at high reasoning effort.** It generates security-sensitive code
   (RLS, auth, edge functions) and audit quality depends on it. This is a recommendation, not a
   harness constraint: a smaller model can run the procedure with more owner-visible verification.

## 6. Neutrality rule

This distribution must run on **any agent, any model, any vendor — or by hand**.

1. The core of this repository contains **no harness-specific instructions**. No Pi commands, no
   DSH commands, no Claude or Codex commands in the core path.
2. Harness notes belong in `references/harness.md`, and a per-harness wrapper — when a harness
   needs one — follows the `skills/<harness>/SKILL.md` convention (`references/harness.md` §5).
   None is required. A wrapper does one thing: point back at this file.
3. A human following the same six stages by hand is a supported path, not a degraded one. Never
   assume a tool call is available; state the outcome and let the runner choose the mechanism.
4. Neutrality is about the SI, not about the stack. The target stack and the database schema are
   frozen (§5.2, §7), and this distribution offers no alternative stacks and no lean mode. The one
   layer the owner chooses is the **site's SI provider** (§7): DeepSeek is the reference provider and
   the default, and a different provider is selected through the no-silent-swaps procedure. "Any
   model, any vendor" describes the agent that runs this distribution; it never licenses the agent
   to pick the site's provider on the owner's behalf.

## 7. Frozen technology

Already documented and **must not change** as part of routine work — the SI provider is the one
layer the owner chooses, marked as such below:

- **Hosting:** Cloudflare Workers + Static Assets (`ASSETS` binding, `run_worker_first` for the
  HTML routes), deployed with Wrangler 4. Staging is a `preview` environment on workers.dev;
  production is the owner's custom domain.
- **Server:** one Rust Worker (workers-rs, built by `worker-build --release`) that renders every
  HTML page server-side. A Cargo workspace of small crates: `site-model` (types), `site-render`
  (route table and askama templates), `site-worker` (HTTP, cache, headers, Supabase reads),
  `sanitizer` (HTML allowlist), `contracts` (contract tests) and `xtask` (build tooling).
- **Templates:** askama — compiled, auto-escaped — in `templates/` (layouts, partials, pages,
  admin).
- **Front end:** native HTML5; every page works without JavaScript. Interactivity is small vanilla
  ES-module islands in `islands/<name>/` (chat, admin, editor, CV and the like), loaded per page as
  progressive enhancement and tested with `node --test` and jsdom. Third-party browser code (the
  admin editor's ProseMirror-based core, for one) is vendored with its licence notes, never loaded
  from a CDN.
- **Styling:** hand-written CSS in `styles/` (`tokens.css`, `public/`, `admin/`) with a documented
  class contract and no utility framework; fonts self-hosted as subset woff2.
- **Build:** the Rust `xtask` (`cargo run -p xtask -- build`) writes `dist/site` (hashed, minified
  assets) and `dist/asset-paths.rs`, which the Worker's `build.rs` embeds. No bundler and no Node
  build step.
- **Caching:** Workers Cache API with versioned keys; a KV namespace holds the content version, and
  a content change bumps it through an HMAC-signed, rate-limited purge endpoint.
- **Security headers:** a strict CSP from the Worker (`default-src 'none'`, no `unsafe-inline`,
  only the hashed inline theme-boot script), the full header suite, case and trailing-slash
  canonicalisation by `301`, sanitised rich text, and secrets held server-side only
  (`wrangler secret`, Supabase secrets).
- **Data:** Supabase Postgres with RLS, Auth, Storage and Edge Functions (Deno). The Worker reads
  public data server-side; writes stay service-role inside edge functions, and edge functions are
  deployed in their own owner-gated step, never by the Worker deploy pipeline.
- **Protection:** Cloudflare Turnstile.
- **Toolchain:** Rust stable pinned in `rust-toolchain.toml`, `Cargo.lock` committed, Wrangler 4,
  Node only for Wrangler and the islands' jsdom tests (a minimal `package.json` with no app
  dependencies), Deno for the edge functions.
- **Quality gates:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
  (golden and contract tests included), the islands' `node --test`, and the performance budgets in
  `budgets.json`.
- **CI:** GitHub Actions — `ci.yml` (the Rust gate and the islands tests), `security.yml`
  (gitleaks, cargo-deny, semgrep, zizmor) and `deploy.yml` (Worker only: staging on every push to
  the deploy branch, docs-only paths ignored; production only on manual dispatch against the protected
  environment; the live smoke test follows each, the CORS and ingress checks follow production only).
- **SI features:** the provider is the owner's choice, called from server-side edge functions with the
  key held server-side. **DeepSeek is the reference provider and the default**; a different provider
  is chosen through the no-silent-swaps procedure below and recorded in an ADR, and the site's
  records name the provider actually in use. Changing the provider changes nothing else in the SI
  surface — the SI security layer (`jev`, `references/prompt-guard.md`) and the controls in
  `references/secure.md` §7 hold for whichever provider is chosen.
- **Database:** `DATABASE_SCHEMA.md` — every table, view, RPC, policy, grant, storage rule and
  seed, plus the §12 audit. It is the source of truth and is not edited to fit a shortcut.

**The stack is frozen; versions are not.** Resolve every tool and dependency — the Rust toolchain,
workers-rs and `worker-build`, askama and the other crates, Wrangler, the vendored island code, the
Supabase CLI and Deno — at its **newest available** version within the frozen major, never an older
release, and record what was installed in the release manifest. The lockfiles still build
reproducibly (`Cargo.lock`, built with `--locked`, and the minimal `package.json` lockfile); they pin
what the build resolved, not a version this document froze.

The inherited **no silent swaps** rule stands: if something genuinely cannot be done on this
stack, stop and ask the owner, then record the decision.

## 8. Progressive loading

Load only what the current stage needs. Never dump a reference the stage does not use.

| Stage | Load | Do NOT load yet |
|---|---|---|
| Intake | `intake.md`, `harness.md` | schema, deploy, security |
| Design | `design.md` | schema, deploy, security |
| Build — scaffold | `build.md`, `pitfalls.md` | security audit, schema |
| Build — data layer | `schema/*` | deploy |
| Build — sections, content, features | `build.md`, `contact-form.md`, `admin-mfa.md`, `pitfalls.md` | deploy |
| Publish | `deploy.md`, `secure.md`, `contact-form.md`, `assurance.md` | — |
| Distribute | `distribute.md` | — |
| Operate | `operate.md`, `secure.md`, `pitfalls.md`, `assurance.md` | — |

**Status of this table:** every reference in the Load column exists (§9). Load them by stage; do
not load a reference the current stage does not need. `references/prompt-guard.md` (the `jev` SI
security layer) loads at Build — features, again at the go-live gate, and in Operate, because the
screen ships in the default build; it is skipped only when the owner has opted out of the screen.

Two rules keep the loading honest:

1. **The design conversation must not load the schema.** The owner is choosing colours and layout,
   not tables.
2. **Schema work must not load the deploy guide.** Mixing them produces diffs no one asked for.

`DATABASE_SCHEMA.md` is loaded whole only when the data layer is the current task; once
`references/schema/` exists, load the domain you need, not the whole file.

## 9. Reference index

The references, and what each owns. **Every one of them exists.** These references are the authoritative path for building and operating the site.

| Reference | Owns | Status |
|---|---|---|
| `references/state-layout.md` | Durable state: registry, manifest, decisions log, runs, lock | **exists** |
| `references/intake.md` | The hand-held conversation, the seeded questionnaire (Q1–Q32, plus questions minted at the frontier), the placeholder rule, the sandbox and account setup | **exists** |
| `references/design.md` | Derives design tokens, the wireframe and the design contract from the recorded intake answers; owns owner gate #1 | **exists** |
| `references/build.md` | Scaffold, sections, content model, features | **exists** |
| `references/contact-form.md` | The contact form end to end: endpoint contract, spam gate, mail delivery through Cloudflare Email Sending, the stored inbox and the proof that a message actually arrived | **exists** |
| `references/admin-mfa.md` | The admin second factor: project TOTP switches, enrolment screen, code step at sign-in, the `aal2` policy and the same assertion in service-role functions | **exists** |
| `references/deploy.md` | Domain, hosting, CI, staging-first, rollback | **exists** |
| `references/secure.md` | Security defaults, RLS audit, verification checklist | **exists** |
| `references/prompt-guard.md` | The `jev` SI security layer: pre-provider classifier screening of visitor text — design rules, the question sets, how to validate one against your own traffic, and what it costs | **exists** |
| `references/assurance.md` | Specification vs evidence, the artifact set a release must show, the rules for accepted risk, the independent-review artifact, and the order to close gaps in | **exists** |
| `references/distribute.md` | `llms.txt`, JSON-LD, markdown surfaces, schema.org | **exists** |
| `references/operate.md` | Edits by conversation, backups, monitoring | **exists** |
| `references/pitfalls.md` | Hard-won traps (iOS zoom, anchors, PAT churn, and more) | **exists** |
| `references/harness.md` | How to run this repo on any harness, or by hand | **exists** |
| `references/schema/` | `DATABASE_SCHEMA.md` split by domain, loaded on demand | **exists** |

The documentation and references in this repository define the complete architecture and procedure for building the site. Never invent a reference or quote a file that does not exist.

## 10. Durable state

Every site is a long-lived registered project, not a one-off task.

- State lives on disk under `ad-home/`, following `references/state-layout.md`.
- The unit of work is a **site**. A change to a site is a **run**.
- **Restart reconciles from disk. Chat is never authoritative.** If it is not in the manifest, the
  decisions log or a run report, it did not happen.
- Read the manifest and the latest run report before acting on an existing site.
- The helpers that create and mutate that state live in `scripts/ad-*.sh`: `ad-home.sh` (`init`,
  `lock`, `unlock`, `status`), `ad-new-site.sh` (register a site), `ad-update.sh` (mutate one
  field), `ad-status.sh` (read-only summary) and the sourced `ad-lock.sh` (shared lock logic).
  `$AD_HOME` and `$AD_SESSION_ID`, the `--owner`/`--session` flags and the `0`/`1`/`2` exit codes
  are their whole contract; `references/state-layout.md` documents them.

## 11. Fail closed

Unknown account, missing key, ambiguous permission, leftover placeholder: **one concise question to
the owner, never a guess.**

1. No invented credentials, no assumed permissions, no "probably fine".
2. No silent swaps of technology or services.
3. No placeholders left in a live artifact. A placeholder name must be flagged and replaced before
   the owner approves going live.
4. If a gate fails, stop. Fix it or report it. Do not proceed and mention it later.
5. If two readings of the owner's intent are possible and the difference is expensive, ask which
   one they meant.
6. If you cannot verify something, say so plainly in your report; never present an unverified claim
   as verified.

## 12. Reporting style

Report outcomes, not mechanics. The owner should read: the design, the page, the deploy, the
blocker, the decision.

| Say | Not |
|---|---|
| "Your home page is ready to look at — here is the private link." | "Staging deploy succeeded on the preview worker." |
| "I need $12 a year for your domain name." | "Cloudflare Registrar quote pending." |
| "The site is live at `example.com`." | "Custom domains attached, TLS active." |
| "I found a security problem in the contact form and fixed it." | "RLS policy on `messages` was permissive." |

Never expose internal bookkeeping vocabulary (state files, run id, lock, registry row) in
owner-facing text. Keep it in the records. Mentioning a service name is allowed when the owner
asked, or when a decision needs informed consent.

## 13. Guard checklist (self-check before finishing a turn)

- [ ] State is on disk and consistent: the site row, the manifest, the decisions log.
- [ ] No gate was passed without the owner's explicit approval (§4).
- [ ] Every claim in my report was verified by me, with evidence (§5.3).
- [ ] No technology was swapped silently (§7).
- [ ] I loaded only the references the current stage needs (§8).
- [ ] I did not cite a reference that does not exist (§9).
- [ ] Owner-facing text is in outcomes language, no infrastructure jargon (§2, §12).
- [ ] Nothing destructive or irreversible was done without approval (§4.4).
- [ ] I did not guess: an unknown became one concise question (§11).
