# Demo Interactive Portfolio — local sandbox

A **local demo** built with the `interactive-portfolio` skill. Purple/creative, light-only,
witty + warm. Placeholder persona **Zygfryd Niewiadomski-Nieśmiałek**.

> All content (identity, roles, testimonials, email/socials) is **fictional** demo data.
> Replace it before any real launch.

## Stack
One Rust Cloudflare Worker (workers-rs 0.9) renders every page server-side with askama 0.16
templates. Native HTML5: every page works without JavaScript; two small vanilla ES-module islands
add motion and an in-place chat. Hand-written CSS in `styles/`, self-hosted Libron fonts. A typed
in-process data module (`crates/site-model`) stands in for Supabase (see
`adr/ADR-0001-local-data-demo.md`). **No cloud accounts, no keys, no security boundary claimed** —
this is a local demo only.

```
Cargo.toml, Cargo.lock, rust-toolchain.toml   # workspace, Rust 1.100.1 + wasm32
crates/site-model     # typed persona + content, related-links resolver, canned chat answers
crates/site-render    # route table + askama page structs (path in, status + HTML out)
crates/site-worker    # Worker: 301 canonicalisation, GET/HEAD only, render, security headers + CSP
crates/xtask          # `cargo run -p xtask -- build` -> dist/site + dist/asset-paths.rs
templates/            # layouts/, partials/, pages/
styles/               # tokens.css + public/*.css (concatenated in xtask's CSS_ORDER)
islands/motion/       # typewriter, scroll reveal, print button (home, CV)
islands/chat/         # demo SI chat answered in place (contact, document pages)
public/               # llms.txt, robots.txt, sitemap.xml, fonts/ (Libron, OFL)
wrangler.jsonc        # local `wrangler dev` only; no KV, no vars, ASSETS binding
package.json          # pins Wrangler (`npx wrangler`) and runs tests/worker-smoke.test.mjs
tests/                # `node --test` runtime smoke test against the real Worker
```

## Run
Put the rustup toolchain on `PATH` (Homebrew cargo ignores `rust-toolchain.toml`), then:
```bash
cargo run -p xtask -- build     # dist/site (hashed CSS/JS, public files) + dist/asset-paths.rs
npm ci                          # installs the pinned Wrangler (package.json, Node used for nothing else)
npx wrangler dev                # runs worker-build --release, serves http://localhost:8787
```
`wrangler dev` needs `worker-build` (`cargo install worker-build`) and the Wrangler pinned in
`package.json`; run it as `npx wrangler`, not a global install. `worker` 0.9 calls
`tracing.getActiveSpan()` from `cloudflare:workers` on every request, and the workerd inside older
Wrangler releases (e.g. 4.125) lacks it: every page then answers 500 with "Critical error". It runs
in local mode with no account and no secrets. This sandbox is never deployed.

## Verify
```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # 24 tests: data module, every route, 404, chat without JS,
                                # escaping, canonical redirects, sitemap/llms parity, CSP, xtask
cargo check -p site-worker --target wasm32-unknown-unknown
cargo run -p xtask -- build && npm test   # runtime smoke test: boots the Worker in local workerd,
                                          # checks every route kind, headers, 301, 404, assets
```

## Routes
| Path | Page |
|---|---|
| `/` | Home (Main Character, about, skills, experience, collections, testimonials) |
| `/services`, `/services/:slug` | Services hub + docs |
| `/technologies`, `/technologies/:slug` | Technologies hub + docs |
| `/cv` | CV (English, Print/Save-as-PDF) |
| `/contact` | Contact + demo SI chat |
| anything else | 404 |

## Docs
- `docs/PROJECT_REFERENCE_ARCHITECTURE.md` — design system, class contract, routes, surfaces
- `adr/ADR-0001-local-data-demo.md` — deviation register against the reference stack

## Next steps (require real accounts — not in this demo)
Move to the full reference stack and run the later stages of the skill: Supabase data plane,
Turnstile, edge functions, KV-versioned cache, deploy pipeline, RLS/auth/storage hardening, backups.
