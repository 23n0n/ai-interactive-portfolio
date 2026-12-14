# references/pitfalls.md — traps paid for in production

Every entry below comes from live production experience on this stack, or from the reference implementation's own history. They are cheap to avoid
and expensive to rediscover. Read this before the scaffold, before the sections, before the security gate.

## How to read an entry

Each entry has four parts:

- **Symptom** — what the owner or the user sees.
- **Cause** — the actual mechanism, not the first plausible one.
- **Fix** — the change that closed it in production.
- **Check** — the check that would have caught it earlier, or the honest statement that no local
  check caught it and what now does.

Sibling references are cited by path only, and this document makes no claim about whether they
exist.

---

## A. iOS Safari keyboard and zoom

This is the most expensive cluster on the reference: six production deploys in one session, most of
them a fix for the previous fix. The order below is the order the team paid it in.
Read A1 first, then the wrong-fix ladder A2–A4 so you do not walk it again.

### A1. iOS auto-zooms any focused text input under 16px

- **Symptom.** On iOS Safari, focusing the chat input (or the public CV download email input)
  zooms the whole page: the drawer enlarges and the send button drifts off-viewport. It persisted
  after the earlier keyboard and overflow fixes had shipped.
- **Cause.** iOS Safari auto-zooms the viewport when a focused text input has a computed
  `font-size` below 16px. The chat input and the CV email input used the small body step
  (`--text-sm`, 14px); only the base `input` rule was 16px, so only the two explicit overrides
  were wrong.
- **Fix.** Every focusable text control is at least `font-size: 1rem` (16px) — `input`, `textarea`,
  `select`, contenteditable — set once in the base layer on the element selectors, so a component
  class cannot shrink it. Do not let a component override the size of a form control.
- **Check.** In the browser (or Playwright mobile emulation) assert
  `getComputedStyle(el).fontSize === "16px"` for every text input on every route that has one,
  including dialogs and the drawer. The reference added exactly this assertion — but only after
  the bug.

### A2. Wrong fix — global `interactive-widget=resizes-content` broke the whole mobile view

- **Symptom.** The user reports the entire mobile view is broken immediately after deploy.
  Keyboard-open resized the whole page, not just the drawer.
- **Cause.** The viewport meta in the base layout was changed globally to
  `interactive-widget=resizes-content` to make the keyboard shrink the layout. It resizes the whole
  page on keyboard open, which was worse than the original complaint.
- **Fix.** Revert the meta in `layouts/base.html`; scope the drawer to `visualViewport.height` only
  while the input is focused (in the chat island). A per-component problem must not be solved with a
  global viewport meta.
- **Check.** No local check caught it: the fix passed local Playwright and shipped, and the
  regression was reported by the user. The check that would have caught it is a real-device (or
  WebKit mobile) pass with the keyboard open before dispatch, plus a served-meta assertion after
  deploy. The reference now verifies the served meta is clean and runs a mobile overflow audit at
  320/375/390.

### A3. Wrong fix — `overflow-x: clip` on `html`+`body` triggers WebKit bug 150715

- **Symptom.** iOS Safari renders the page "too large" and the user must pinch out; the chat
  keyboard appears dead. This replaced A2's regression.
- **Cause.** `overflow-x: clip` on `html` plus `body` triggers WebKit bug 150715 — excessive
  enforced zoom when the body has `overflow: hidden`. The clip was redundant: the real overflow
  source had already been fixed with `text-wrap: balance` plus wrapping.
- **Fix.** Remove `overflow-x: clip` from `html` and `body`. Fix the actual overflowing element and
  verify zero overflow without any root clip in **both** Chromium and WebKit.
- **Check.** Serve the built CSS and assert no root `overflow-x: clip`; run the overflow audit at
  390px in Chromium **and** WebKit. Chromium-only checks passed while WebKit (the engine iOS
  actually uses) failed — engine coverage is the check.

### A4. Wrong fix — `top: 0` plus `height = visualViewport.height` pushes the drawer off-screen

- **Symptom.** On iPhone, when the keyboard opens, the drawer header and input vanish entirely.
- **Cause.** The drawer was pinned at `top: 0` with `height = visualViewport.height`. iOS scrolls
  the visual viewport (`visualViewport.offsetTop`) to reveal the focused input, which pushes the
  fixed panel up out of the visible area. `visualViewport.height` alone is not the visible region
  once `offsetTop` is non-zero.
- **Fix.** Make the drawer full-screen (`inset-block: 0`) so it never moves, and pad the bottom by
  the keyboard height: `max(0, innerHeight - visualViewport.height - visualViewport.offsetTop)`,
  written to a CSS custom property by the island; the input row lifts above the keyboard.
- **Check.** Browser assertion on the mobile viewport: panel full-screen (`headerTop = 0`), bottom
  padding equal to the computed keyboard height, send button inside the visible height. Include
  `offsetTop` in the keyboard-height math — the test that passed before this bug did not.

### A5. Horizontal overflow re-triggers iOS enforced zoom

- **Symptom.** A long user message bubble overflows the right edge and the send button disappears
  again — the A1 zoom, re-triggered.
- **Cause.** Horizontal overflow triggers iOS enforced zoom. A long unbreakable token, plus flex
  or grid children without `min-width: 0`, made the bubble wider than the viewport.
- **Fix.** Drawer `overflow: hidden`; messages scroller `overflow-x: hidden`; `overflow-wrap:
  anywhere` and `min-width: 0` on bubbles and rendered-text containers; `min-width: 0` plus
  `flex-shrink: 0` on the input form.
- **Check.** Render a 400-character unbreakable token and assert
  `scrollWidth === clientWidth` on the scroller, no element exceeds the viewport, and the send
  button is within bounds. Add this to the mobile audit for any message or card list that accepts
  user text.

> **Ladder warning.** A2, A3 and A4 were each a fix for the previous symptom and each created the
> next one. Ship the A1 font-size fix first: it is the root cause of the "zoom" family. If it is
> still zooming after that, the remaining cause is horizontal overflow (A5), not the viewport meta.

---

## B. Anchors and layout around them

### B1. A hash link lands under the sticky bar, or jumps after an island loads

- **Symptom.** A `#hash` link (footer "Download CV", "Contact") scrolls to the section but the
  heading is hidden under the sticky navigation, or the page jumps away a moment later. Reproduces
  on first load only; a warm reload hides it.
- **Cause.** The target is in the server-rendered HTML, so it exists — but nothing offsets the
  sticky bar, and an island (banner, widget, image without dimensions) inserts content above the
  target after the browser has already scrolled. A target inside a collapsed `<details>` or tab
  panel is present but invisible.
- **Fix.** `scroll-margin-top` from a token on every anchor target; reserve the island's space in
  CSS before it runs (fixed `min-height`, `aspect-ratio`, `width`/`height` on images); open the
  owning `<details>` from `:target` or a tiny `hash-anchor` island, with the no-JS state expanded;
  generate navigation from one anchor list so a link can never point at a missing id.
- **Check.** Cold-cache first-load test: open `/#<anchor>` in a fresh browser context (empty cache,
  no prior scroll), with JavaScript on and off, assert the target is in view and not covered by the
  bar. Run it for every advertised anchor, and again as an in-page click. It is a **named gate** in
  `references/build.md` §3.1, not a local experiment.

---

## C. Dependencies, build and routes

### C1. Lockfile pinned to a private mirror breaks CI with 403 on fresh install, silently

- **Symptom.** CI (and Dependabot) fails on a fresh `cargo build --locked` or `npm ci` with `403`
  against a host the runner cannot reach. It also silently blocks every dependency bump.
- **Cause.** An SI/cloud scaffold wrote a lockfile or a Cargo `[source]` replacement against a
  private package mirror or a sandbox cache. All runtime dependencies are public; there was never a
  reason for the mirror.
- **Fix.** Add `.npmrc` with `registry=https://registry.npmjs.org/`, remove any `[source]` block
  from `.cargo/config.toml`, regenerate both lockfiles, and confirm the locked installs are green in
  CI.
- **Check.** Grep both lockfiles for every host other than crates.io and `registry.npmjs.org`
  before the first push, and run the locked installs in a clean CI job that has no local cache.
  Fail the job on a single foreign host.

### C2. Route case and trailing slash — two URLs for one page, or a route that vanishes

- **Symptom.** `/About` and `/about/` answer `200` with the same page (duplicate content, split
  caches), or a machine-readable route such as `/llms.txt` answers `404` because the file was named
  with capitals.
- **Cause.** Nothing canonicalises the path: the route table matches exactly, the asset layer
  applies its own trailing-slash rule, and a differently cased request misses the route or is
  served as a second page.
- **Fix.** One canonical form (lowercase, one trailing-slash policy) declared in the route table;
  the Worker answers any other letter-case or slash variant with a `301` to the canonical path,
  before routing and before the cache lookup. Static file names on disk are lowercase.
- **Check.** A contract test that requests every route in its case and slash variants and asserts
  `301` to the canonical path (or `200` for the canonical one), plus a probe of every machine-readable
  route after each build.

### C3. Building the Worker before the assets compiles in stale or missing hashed URLs

- **Symptom.** The page loads with unstyled content or `404` for `site.<hash>.css` and the island
  modules, although both builds were green. Or the Worker works locally and fails after deploy.
- **Cause.** The hashed asset URLs are compiled into the Worker from `dist/asset-paths.rs`
  (`build.rs`). Building the Worker first — or reusing an old `dist/` — embeds the previous
  hashes or the empty development fallback.
- **Fix.** One fixed order everywhere (local script, CI, deploy): `xtask build`, then
  `worker-build --release`, then `deploy-config`, then `wrangler deploy`. The deploy job runs
  from a clean checkout with `dist/` removed first.
- **Check.** A post-build check (`xtask verify-built-worker` style) that the built Worker contains
  every hash listed in `dist/manifest.json`, and a live smoke test that fetches the stylesheet and
  the boot module named in the served HTML.

### C4. Two sitemap generators drift; canonical URLs 307 instead of 200

- **Symptom.** `sitemap.xml` lists URLs that redirect (307) instead of serving 200, and the staging
  and production sitemaps disagree.
- **Cause.** Both the Worker and an edge function generated a sitemap from different data;
  trailing-slash / canonical rules were applied in only one of them.
- **Fix.** Single source: the **`sitemap` edge function** only; remove any Worker-rendered
  sitemap; make canonical URLs explicit (with or without a trailing slash, as the route table
  says) with the correct priorities and `lastmod`.
- **Check.** Fetch every URL in `sitemap.xml` and assert `200` with no redirect; diff
  `sitemap.xml` between production and staging. The reference verified 103 URLs, zero bare paths,
  zero duplicates, prod == staging.

### C5. The package manager's Rust has no `wasm32` target and ignores the pin file

- **Symptom.** `error[E0463]: can't find crate for core` or "the `wasm32-unknown-unknown` target
  may not be installed" on `worker-build`, although `rust-toolchain.toml` lists the target; or
  CI uses a different compiler than the laptop.
- **Cause.** A distribution-packaged `cargo`/`rustc` (for example from a system package manager)
  does not read `rust-toolchain.toml` and ships no wasm standard library.
- **Fix.** Use rustup's toolchain: put it first on `PATH` in every script and CI setup step, and
  fail fast when `rustc -V` differs from the pin.
- **Check.** The first CI step prints `rustc -V` and `rustup target list --installed` and compares
  them with the pin file.

### C6. Host-only crates leak into the Worker's wasm graph

- **Symptom.** The Worker bundle grows by hundreds of KB, cold start and CPU time rise, and a
  deploy fails the platform's size or startup check — after a change that "only touched tooling".
- **Cause.** A crate meant for the host (YAML, test harness, asset generator, a large Unicode or
  regex dependency) became a normal dependency of `site-worker`, directly or through a shared crate.
- **Fix.** Keep tooling in `xtask` and `contracts`, which `site-worker` never depends on; share
  only `site-model`/`site-render`/`sanitizer`, which are wasm-clean. Turn heavy dependencies on
  per-crate feature, not workspace-wide.
- **Check.** A contract test that runs `cargo tree -p site-worker --target wasm32-unknown-unknown
  -e normal` and fails on a deny-list of crate names, plus a size budget on the built Worker.

### C7. A build that needs runtime configuration at build time

- **Symptom.** The Worker builds, deploys, and answers every request with an error because a public
  value (`SUPABASE_URL`, the publishable key) is missing; or a secret is found inside `dist/`.
- **Cause.** Configuration was read with `env!`/`option_env!` or written into a build input, so it
  is baked in (and secret-looking text reaches the artifact) instead of read at runtime from the
  Worker's bindings.
- **Fix.** No build-time variables: values are Worker secrets (`wrangler secret put`), read
  through `env.secret(..)` at runtime; a missing one fails closed with a clear `503`, not a
  panic. `env!` on secret names is banned by a lint.
- **Check.** CI scans `dist/` and the built Worker for secret shapes, and a request against the
  deployed preview (not just a green upload) proves the configured and the missing-secret paths.

---

## D. Security surfaces

### D1. An inline script the CSP hash does not cover

- **Symptom.** The `Content-Security-Policy` header looks strict (`default-src 'none'`, no
  `'unsafe-inline'` in `script-src`), but the console shows the inline theme-boot script blocked —
  the page flashes the wrong theme — or someone "fixes" it by adding `'unsafe-inline'`.
- **Cause.** The policy lists `sha256-` hashes of the inline scripts, but the script in the page
  differs by one byte from the hashed text: an askama expression inside it, a trailing newline,
  re-indented whitespace, or a minifier that rewrote it. A hash that matches nothing is not a CSP.
- **Fix.** An executable inline script is **literal text**, kept in a file (`islands/core/theme-boot.js`)
  and included verbatim; the build hashes exactly that text (minus the one trailing newline the
  include adds) and writes the hash list the Worker puts in `script-src`. A build rule fails on any
  template expression inside an executable inline script, and on `on*=` handlers and `javascript:`
  URLs. Islands load as external modules from `'self'`; the policy is static. `style-src`
  never carries `'unsafe-inline'`: inline styles (`style=` attributes, injected `<style>`) are moved
  to classes and `data-*` attributes; collect violation reports before tightening.
- **Check.** Render every page type, parse the CSP header, recompute the SHA-256 of **every**
  executable inline script in the response body, and assert each is in `script-src`; assert
  `'unsafe-inline'` is absent from **every** directive (`script-src` and `style-src` included) and that
  no rendered page carries a `style=` attribute or inline `<style>`. Run the same page set in Chromium and WebKit and
  assert zero CSP violation reports.

### D2. Revoking a "dead" anon grant without checking every reader — the `cv_settings` incident

- **Symptom.** CV downloads break in production. The anon `SELECT` grant on `cv_settings` was
  revoked as dead, but `generate-cv` reads that table with the anon key, so the function started
  returning nothing useful.
- **Cause.** "Dead" was assumed from the browser surface, not from the server-side readers. An edge
  function using the publishable/anon key is a legitimate anon reader.
- **Fix.** The settled model: `anon` holds **no base-table grant at all** — every public read goes
  through a `*_public` view, and a function that needs a column the public view prunes (`cv_settings.creation_prompt`)
  uses the **service-role** client. That removes the whole class: there is no "dead grant" to misjudge, and
  a column added to a registry later is not public by default. When touching an anon grant, keep
  the invariant and re-run the probe; never re-widen the base table to fix a function.
- **Check.** A grant audit that cross-references every table against function readers and performs
  a REST probe with the publishable key, run as part of the final RLS audit — not a code reading
  alone.

### D3. Rate limit keyed on a client-supplied IP header is bypassable

- **Symptom.** The per-IP rate limit can be bypassed by sending a fake `cf-connecting-ip` or
  `x-forwarded-for` header.
- **Cause.** If the edge-function platform forwards the client-supplied header instead of stripping
  it, `check_rate_limit` keys on attacker-controlled input.
- **Fix.** Run the IP-header trust test. Trust exactly one header — the one the trusted ingress sets
  (`cf-connecting-ip`, forwarded by the Worker on the reference) — and **never** read
  `x-forwarded-for`: not as a primary, not as a fallback. When that header is absent, fail closed
  (structured error + alert) rather than keying the limit on input the caller controls. If the
  platform does not strip the header, move the limit to the Worker, where the platform-set value is
  available.
- **Check.** Send the spoofed `cf-connecting-ip` / `x-forwarded-for` burst **through the trusted
  ingress** and assert the limit still triggers on the real client address; a **direct call to the
  function URL without the ingress secret must fail** (`401`/`403`) rather than reach the rate-limit
  key; and a **distributed-source variant** from several source networks, with the headers rotated,
  still keys on the real address. This is a mandatory test in the security self-test, not an
  optional one.

### D4. Raw HTML inserted through `|safe`

- **Symptom.** A stored value containing `</script>` or `<img onerror=…>` executes on a page; or
  JSON in an island data block breaks the page when a title contains `<!--`.
- **Cause.** A template marked a string `|safe` "because it was already escaped", or built JSON by
  string concatenation. Each output context (HTML text, attribute, URL, JSON in `<script>`, XML,
  header) needs its own escaper and one place that applies it.
- **Fix.** askama auto-escape everywhere; `|safe` only on the `sanitizer` crate's output and on
  strings produced in Rust by a named escaper (serde JSON with `<` replaced by `\u003c` for
  `<script type="application/json">` and JSON-LD). Check `href`/`src` against a scheme allow-list
  before the attribute escaper. XML, JSON and plain-text outputs come from Rust code, not from
  HTML-escaping templates (their quote and apostrophe escapes differ).
- **Check.** An escaping contract with an allow-list of `|safe` uses and a lint (clippy/semgrep
  rule or a test grepping `templates/`) that fails on any other; hostile fixtures through every
  escaper: `</script>`, `<!--`, `]]>`, U+2028/2029, bidi overrides, `javascript:`, `JaVaScRiPt:`,
  `&amp;` double-escape bait.

---

## E. Supabase CLI and deploy

### E1. `supabase link` / `db push` before `supabase login` fails with `Access token not found`

- **Symptom.** The data-layer stage fails with the exact string `Access token not found`.
- **Cause.** The CLI is unauthenticated: `supabase link` / `supabase db push` ran before
  `supabase login --token <PAT>`. The CLI does not fall back to the dashboard session.
- **Fix.** Before link/push: create a PAT (dashboard → avatar → **Account settings → Access
  Tokens** → Generate new token), run `supabase login --token <PAT>` (or have the owner complete
  interactive `supabase login`), and supply the DB password via `SUPABASE_DB_PASSWORD` if `link`
  prompts. Do this before the data-layer stage, not on first failure.
- **Check.** Run `supabase projects list` (or `supabase db push --dry-run` against the linked
  project) as the first command of the data-layer stage on a fresh machine; it fails fast if the
  token is missing.

### E2. PAT churn

- **Symptom.** CI deploys and migrations start failing with auth errors, with no code change.
- **Cause.** The Supabase PAT behind `SUPABASE_ACCESS_TOKEN` was rotated or expired. The same token
  is both the local CLI login and the GitHub secret, so one rotation breaks both.
- **Fix.** Refresh the PAT in the dashboard (Account settings → Access Tokens) and update the
  `SUPABASE_ACCESS_TOKEN` GitHub secret with the fresh token.
- **Check.** A deploy precondition that calls a scoped Supabase API with the token and fails with a
  clear message before the deploy steps run. On the reference this was recorded as a recurring trap,
  not a one-off.

### E3. Migration history desync blocks `supabase db push`

- **Symptom.** `supabase db push` is blocked with a migration-history conflict; recorded as
  "migration history desynced (legacy remote version names vs regenerated local) - db push needs
  documented migration repair on live DB first".
- **Cause.** Local migration files were regenerated with new version names while the remote history
  kept the legacy names. **Production and staging are separate Supabase projects** (the pair the
  Free plan affords — `references/operate.md` §7 ADR-0012): pending migrations are applied to
  staging first, and only then to production, so schema changes never first touch production — and
  each project carries its own history, which is what has to be brought back in step.
- **Fix.** Document a migration repair on the affected project first (`supabase migration repair`),
  then push. For renames, use the additive-then-cleanup pattern the reference used for `hero` →
  `spotlight`: apply an additive migration (new keys + new section row), re-key the code, deploy,
  then apply a cleanup migration that drops the old keys. Zero downtime.
- **Check.** Compare `supabase migration list` local vs remote before authoring new migrations, and
  run the same comparison in CI — against the staging project first. Never push onto a desynced
  history.

### E4. Edge functions belong to the project they are deployed to — a staging deploy is not production

- **Symptom.** Deploying an edge function changes the environment it lands in immediately, even when
  the intent was to test on staging.
- **Cause.** **Production and staging are separate Supabase projects** (the pair the Free plan
  affords — `references/operate.md` §7 ADR-0012), each with its own database, functions and keys, so
  a staging function deploy proves nothing about production and a production function deploy is live
  the moment it lands.
- **Fix.** Treat every production edge-function deploy as a production change: migrations applied
  before schema-dependent code, the function set promoted staging-first, a recorded rollback, and
  explicit go-live approval. Never assume a staging worker deploy proves anything about the
  production functions.
- **Check.** A pre-deploy diff of `supabase/functions/**` that flags production function changes as
  production-affecting, and a parity checklist that names, for every function, the project and
  environment it was promoted to.

### E5. No backups = no site

- **Symptom.** Content loss. The database holds every section, document and setting; there is no
  copy anywhere else.
- **Cause.** Backups were deferred as an operations task.
- **Fix.** Before launch: schedule the `supabase db dump` plus a Storage export, keep the daily,
  weekly and monthly tiers (14 days, 8 weeks and 12 months), store the copies **off** the Supabase
  project's own platform, and test one restore. The backup policy, the destination rule and the
  restore procedure are in `references/operate.md` §3.
- **Check.** Restore the dump into a scratch database and load one page from it. A configured
  backup that was never restored is an unverified claim — so the restore is repeated at least
  monthly and the date is recorded in the run report.

### E6. A hand-made dashboard object collides with the next migration

- **Symptom.** `supabase db push` fails, or succeeds while the live schema disagrees with the migrations: a table, column or view exists in the dashboard but in no migration file (or the reverse). This is schema drift, not migration-history drift — `supabase migration list` can still be clean.
- **Cause.** An object was created or changed by hand in the Supabase dashboard. Migrations are the single source of truth, so a hand-made object is drift, not a second source; the next migration that touches the same object collides with it.
- **Fix.** Reconcile in the direction of the migrations — never the reverse. Bring the dashboard object into a migration, or drop it and re-create it through a migration. The fix is a *migration*, not another dashboard edit, and the applied migrations are the record.
- **Check.** Compare the live schema against the migration files before pushing, and treat any object with no migration as drift. The RLS audit in `references/secure.md` re-runs after every schema change, so an un-migrated object is also un-audited RLS; `references/deploy.md` requires migrations applied before schema-dependent deploys.

---

## F. Distribution surfaces

### F1. Copy reused as SERP metadata overflows the caps

- **Symptom.** Site audit flags: homepage title 102 characters, homepage meta description 317
  characters, and static pages missing a meta description and an `h1`. Search results show
  truncated text.
- **Cause.** The full marketing copy was emitted unchanged into `title`, `description` and the
  static routes, instead of being derived for the SERP surface.
- **Fix.** A `compact_description()` helper in `site-render` that cuts at a 155-character word
  boundary; cap the homepage title (`og:title` keeps the full value); add meta description and `h1`
  to the static routes; `noindex` pages that are not meant for search. Do not change visible content.
- **Check.** A live audit asserting every page's meta description is ≤160 characters and the title
  is within cap, plus a static-route check for `h1` and `description`. The reference verified this
  live after deploy.

---

## G. Worker, Wrangler and assets

### G1. `run_worker_first` and the asset layer disagree with the route table

- **Symptom.** A page is served as a stale static file with no security headers, or a route answers
  `404`/`307` from the asset layer instead of the Worker, only in deployment.
- **Cause.** With Static Assets, a request that matches a file (or a directory with
  `auto-trailing-slash`) is answered by the asset layer unless `run_worker_first` routes it to the
  Worker first. A hand-written list drifts from the routes.
- **Fix.** Derive the `run_worker_first` patterns from the route table (every `serve: worker` row;
  negated patterns for `/assets/*` and byte-static files) and let a contract test compare the two.
  Never put an HTML page in `static/`.
- **Check.** `cargo test -p contracts` parses `wrangler.jsonc` and fails when its asset routing
  differs from the route table; the live smoke test asserts the security headers on one asset-served
  and one Worker-served URL.

### G2. Bindings do not inherit into `env.*`

- **Symptom.** The preview deploy works and production (or the reverse) throws "binding not found"
  — typically the KV namespace or the email binding.
- **Cause.** In `wrangler.jsonc`, `kv_namespaces`, `send_email` and similar bindings declared at the
  top level are **not** inherited by `env.<name>`; each environment must repeat them.
- **Fix.** Declare every binding in every environment, with that environment's own namespace id
  (ids from CI variables, written by `deploy-config`, not committed).
- **Check.** A contract test that asserts the same binding names in the top level and in every
  `env.*`, and `wrangler deploy --dry-run` for each target in CI.

### G3. Local dev uses the real account

- **Symptom.** A local run edits the real KV namespace or sends real mail; or `wrangler dev` asks
  for a login and hangs.
- **Cause.** `wrangler dev` without `--local` uses remote bindings, and a `CLOUDFLARE_API_TOKEN` in
  the shell gives it the keys to the account.
- **Fix.** Local development only with `wrangler dev --local` and `CLOUDFLARE_API_TOKEN` unset;
  local secrets in a gitignored `.dev.vars`; deploys only from CI (`references/deploy.md`).
- **Check.** The local-run script unsets the token and refuses to start without `--local`.

### G4. A bot-challenge zone setting fails the deploy smoke test

- **Symptom.** The deploy job fails at the smoke step with `403` and a "Just a moment…" body,
  although the site works in a browser; the later verification steps never run and the release is
  live but unverified.
- **Cause.** The zone's security level (an "under attack" resting state, or Bot Fight Mode) answers
  every non-browser request with a JavaScript challenge, including the smoke test and the parity
  probe from CI.
- **Fix.** Never weaken the smoke test. Lower the zone level for the duration of the deploy, restore
  it immediately, read it back, and say so in the run report (`references/operate.md`); alias zones
  need the same treatment or the alias check reproduces the failure.
- **Check.** The deploy preflight reads the zone setting and stops with an explicit message before
  uploading anything.

---

## H. Templates and CSS

### H1. Whitespace and markup that differ between runs

- **Symptom.** Golden-file tests fail on whitespace only, inline text gains stray spaces, or two
  builds of the same input differ.
- **Cause.** Indentation inside inline text is data; a template loop or macro emits different
  whitespace than the author wrote; time, hash maps or random ids leak into the output.
- **Fix.** Keep inline text on one line, indent only between block elements, pass an explicit clock
  and sorted collections into render functions, and make the render pure (typed data in, string out).
- **Check.** Render each page twice and assert byte equality; keep golden HTML for one page per
  template and review diffs as content changes.

### H2. A class in a template with no rule, or a rule nobody uses

- **Symptom.** A component looks unstyled on one page only; the stylesheet keeps growing.
- **Cause.** Templates and CSS are written separately and nothing ties the class names together.
- **Fix.** The class contract: `styles/CLASSES.md` lists every class, its layer and its owner;
  state is carried by `data-*`/`aria-*` attributes and a short list of hook classes that script
  toggles. A contract test fails on a template class that has no CSS rule or hook entry, and on a
  hook class that script and CSS disagree about.
- **Check.** `cargo test -p contracts` (class rule) on every build.

### H3. Breakpoints written as custom properties never fire

- **Symptom.** A layout never switches at the "token" breakpoint.
- **Cause.** `var(--breakpoint-md)` is not valid inside `@media` conditions.
- **Fix.** Write breakpoints as literal values (`@media (min-width: 48em)`) from the documented
  list in `styles/tokens.css`'s header, or use container queries; keep tokens for values that
  `var()` can really carry.
- **Check.** A test that greps `@media` conditions for `var(` and fails.

### H4. Content hidden until a script reveals it

- **Symptom.** With JavaScript disabled, blocked or failing, sections are invisible (opacity 0).
- **Cause.** A reveal animation hides elements in plain CSS and relies on an island to show them.
- **Fix.** Hide only under the `js` hook class that the inline theme-boot script sets on `<html>`
  (`html.js .reveal:not(.is-visible)`), only inside `@media (prefers-reduced-motion:
  no-preference)`, and put the whole thing behind a timeout fallback in the island.
- **Check.** Screenshot every page with JavaScript disabled and assert all section headings are
  visible.

---

## I. Islands

### I1. An island that is not progressive enhancement

- **Symptom.** A form, menu or dialog does nothing without JavaScript, or breaks when the module
  fails to load or a CDN is blocked.
- **Cause.** The markup was written for the script (empty container, button with no `href` or
  `form`), not as working HTML that the script improves.
- **Fix.** Start from native elements (`<form method=post>`, `<details>`, `<dialog>`, `popover`,
  anchors); the island adds behaviour to roots marked `data-island="<name>"` and never replaces the
  markup. Server data comes from `<script type="application/json" id="<name>-data">` read with
  `JSON.parse(textContent)`, never through `innerHTML` or globals. Third-party code is vendored with
  its licence note, never loaded from a CDN (the CSP would block it anyway).
- **Check.** Every island has a `node --test` + jsdom test; a Playwright pass runs every page with
  JavaScript disabled and exercises its form and navigation.

### I2. Island module imports that only work in development

- **Symptom.** An island works from source and fails in the built site with a `404` or a bare
  specifier error.
- **Cause.** Relative imports written without the emitted extension, bare specifiers, absolute URLs,
  or computed URLs to hashed files.
- **Fix.** Relative specifiers only, with the real extension; every specifier must resolve to a
  shipped module (the build fails otherwise); hashed static URLs come from the `island-map` and
  `asset_map` the build emits, never from string concatenation.
- **Check.** `xtask build` import check, plus the live smoke test that fetches every module the boot
  script names.

---

## J. Cache

### J1. Cache key built from raw request data

- **Symptom.** A crafted query string fills the cache, or one visitor's response is served to
  another (another language, another `Accept` class).
- **Cause.** The Cache API key included the full URL, an unvalidated query or a header the client
  controls; the stored copy carried `Set-Cookie`, CORS or `Vary` that must be per-response.
- **Fix.** Build the key from the route row, never from raw input: host, path, only the row's
  allow-listed query names with normalised values, the `Accept` class, the `content_version` and any
  day component; encode each component injectively. Store only `200` responses and only an
  allow-list of page headers; apply security headers, CORS and cookies after lookup. Never cache
  error documents or admin pages.
- **Check.** Unit tests on the key function (unknown params, a client `v` parameter, cookies,
  `Origin` do not change the key or create entries) and a live check that an uncached and a cached
  response carry the same security headers.

### J2. Content edit not visible, or purge endpoint abusable

- **Symptom.** An edit in the admin does not appear for up to the cache lifetime; or someone can
  trigger endless cache misses.
- **Cause.** Nothing moved the `content_version` that every key contains, or the bump endpoint
  accepted unauthenticated or replayed requests.
- **Fix.** The content write path calls one signed endpoint (HMAC over timestamp, nonce and body;
  constant-time comparison; short time window; nonce de-duplication; request and write caps that
  respect the KV write limit) that bumps the version in KV; the bump is monotonic. Keep a maximum
  TTL as a backstop for a lost bump, and deliver one trailing bump after a burst so the last edit
  is always invalidated.
- **Check.** Known-answer vectors for the signature, tests for stale, replayed and oversized
  requests, and a live test: edit, bump, fetch, see the new content.

---

## Contact mail and the second factor — traps that look like working code

- **`MFA enroll is disabled for TOTP`.** The enrolment screen is correct and still fails: the hosted
  project has `mfa_totp_enroll_enabled = false`. Read the value from the Management API before
  debugging any client code. Fix it with a surgical PATCH of just the MFA fields — pushing a whole
  `config.toml` can reset captcha and redirect URLs the file does not mention.
- **A successful send that delivered nothing.** The email binding answers success when the request is
  accepted; with the sending domain not onboarded the message is dropped and the form still shows the
  visitor a thank-you. Store the row before the send and check the provider's error codes, or the
  feature "works" in every test and never reaches the owner's mailbox.
- **An abandoned enrolment blocks the next one.** An unverified factor left behind makes `enroll`
  fail with "A factor with the friendly name ... already exists". List factors and unenroll
  `status: 'unverified'` ones before starting again.
- **The QR renders as a corner fragment.** Supabase returns a standalone SVG, sometimes as a data
  URI and often without a `viewBox`; injected verbatim it prints the URI text or clips to its
  intrinsic size. Decode, drop `width`/`height`, add `viewBox`.
- **The `aal2` policy does not cover a service-role function.** Those functions never touch RLS, so
  an `aal1` admin can still invoke them. The assertion has to be in code, in one shared helper.
