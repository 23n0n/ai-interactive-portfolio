# ADR-0001 — Local data module for an interactive-portfolio demo

**Status:** Accepted (demo scope only)
**Date:** 2026-09-04 (deviation register revised 2026-12-14)

**Context:** The `interactive-portfolio` skill mandates the frozen reference stack: a Rust
Cloudflare Worker with askama templates and native HTML5 islands, Supabase as the data plane,
Turnstile, edge functions and a CI/CD pipeline. This build is an approved **local demo** with no
cloud accounts yet ("demo lokalne, konta później"), so nothing that needs an account or a key can
be used.

**Decision:** Build the front end on the reference stack itself — Cargo workspace with
`site-model`, `site-render` (askama), `site-worker` (workers-rs) and `xtask`; templates, styles
and islands laid out as in the reference — and replace only what needs an account. Content lives
in a **typed in-process data module** (`crates/site-model`) standing in for the Supabase data
plane, typed as data (collections, docs, person, skills, experience, testimonials) per the skill's
"content = data, not markup" rule. It runs with `wrangler dev` in local mode.

**Consequences:**
- The site runs fully locally with no external services or keys.
- The data module exposes plain functions (`collection`, `doc`, `related`, `chat_answer`), so a
  Supabase reader in the worker can replace it mechanically. Its flat shapes are not the frozen
  schema and must never leak into the real schema or RLS design.
- No RLS / auth / storage hardening applies. **Security controls are NOT claimed for this build**;
  the strict CSP and security headers are there because the stack ships them, not as a boundary.
- Identity, testimonials and socials are placeholders (fictional persona
  "Zygfryd Niewiadomski-Nieśmiałek") to be replaced before any real launch.

## Deviation register (vs. the frozen reference stack)
| Reference stack | This demo | Why |
|---|---|---|
| Supabase (Postgres/RLS/Auth/Storage), public reads in the worker | Typed in-process data module (`crates/site-model`) | No Supabase account in demo |
| Edge functions (Deno) + SI provider (DeepSeek default) | Canned keyword answers rendered by the worker (`site_model::chat_answer`); the chat island fetches the same page | No API key / backend in demo |
| Turnstile | Omitted | No form that writes anything; no account |
| Workers Cache API + KV content version + HMAC purge endpoint | Omitted; pages answer `cache-control: no-cache` (`no-store` with a chat question) | Content is compiled in; no KV namespace without an account |
| `sanitizer` crate (HTML allowlist for stored rich text) | Omitted | No stored rich text: every value is a compile-time constant rendered through askama auto-escaping |
| `contracts` crate (route/config contract tests) | Route, sitemap, CSP and asset tests live in `site-render`, `site-worker` and `xtask` tests | One route table, four pages; a contract layer adds nothing here |
| Islands tested with `node --test` + jsdom; minimal `package.json` | Minimal `package.json` with Wrangler as the only devDependency, plus one `node --test` runtime smoke test of the Worker (`tests/`); no island tests, islands are progressive enhancement and every route is tested server-side without them | Wrangler must be pinned: `worker` 0.9 needs a workerd newer than older Wrangler releases ship. No jsdom dependency for a demo |
| Hashed, minified assets; subset woff2 fonts | Hashed assets; comment and blank-line stripping only; full Libron woff2 files | No minifier dependency for a demo; fonts copied as shipped |
| Performance budgets (`budgets.json`) | Omitted | No deploy target to measure |
| Hashed inline theme-boot script in the CSP | Not needed: light-only design, no inline script at all | Single theme |
| CI (ci.yml, security.yml, deploy.yml), `preview` env on workers.dev, custom domain | Omitted; `wrangler.jsonc` has no environments and is never deployed | No GitHub/Cloudflare deploy target yet |
