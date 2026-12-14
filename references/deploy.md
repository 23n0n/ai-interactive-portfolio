# references/deploy.md — domain, hosting, CI, staging-first, rollback

Publishing is two events, in this order: a **staging link the owner can click**, then a **public
site on its own domain**. Staging is never skipped and never optional. The stack is the reference
stack — deploying is not a licence to swap it, and the SI provider is the owner's choice, not the
deployer's (`AGENTS.md` §7). The site is a Rust Worker rendering native HTML5; the deploy unit is
**the Worker and its static assets, nothing else** — Supabase (schema, edge functions, Supabase
secrets) changes only in its own owner-gated steps (§3, §6). Deploy runs are recorded
per `references/state-layout.md`; the security controls that back every live target are in
`references/secure.md`; the build commands are in `references/build.md`.

## 1. Staging first

- Build a staging target and give the owner a **clickable link before anything is public**. The
  site reaches status `staging` only when that link exists (`references/state-layout.md`).
- Staging is **`noindex`** at every layer: `robots.txt` plus `X-Robots-Tag: noindex`. It is
  reachable, not indexable, and it is not the deliverable.
- Production is reached only through the **go-live owner gate** (`AGENTS.md` §4, gate 3): say what
  will happen, what it costs, what could go wrong, and what you will do if it does; wait for a clear
  yes. Silence, a maybe or an unanswered question is not approval.
- Push-to-staging is automatic (deploy branch; docs-only paths ignored). Production is always a
  manual dispatch against the protected `production` environment. Neither touches Supabase.
- Verify **both** targets after every deploy — the smoke test and the parity check (§3, §4, §8).

## 2. Environments

One Cloudflare Worker definition, two configured targets, and a separate Supabase project per environment.

| | Staging / preview | Production |
|---|---|---|
| Supabase | the **staging project** — its own database, Auth/JWT issuer, storage buckets, edge functions and keys | the **production project** — the same set, never shared |
| Worker | persistent preview worker | the site worker |
| Host | `<name>-preview.<account>.workers.dev` | custom domains: apex + `www` |
| `workers_dev` | on (workers.dev URL) | `false` |
| Indexing | `noindex` (`robots.txt` + `X-Robots-Tag`) | indexable |
| Deploy config | `cargo run --locked -p xtask -- deploy-config preview` | `cargo run --locked -p xtask -- deploy-config prod` |
| Trigger | push to deploy branch | `workflow_dispatch`, protected `production` environment |
| `www` | — | `301` to apex, applied worker-side |

- `wrangler.jsonc` is the committed base config (main = the `worker-build` output, the `ASSETS`
  binding with `run_worker_first` for HTML routes, the `CONTENT_VERSION` KV binding, **no `vars`,
  nothing secret-looking**). `xtask deploy-config <preview|prod>` derives the git-ignored
  `wrangler.deploy.json` from it — the only place the environment difference is encoded: preview gets
  the workers.dev host, the `noindex` state and the `*-preview` worker name; prod sets
  `workers_dev=false`, attaches the custom domains and the real KV namespace id. `wrangler deploy
  --config wrangler.deploy.json` ships exactly that file. Never hand-edit `dist/` or the generated
  config; a contract test (`cargo test -p contracts`) checks the base config (asset routing equals the
  route table, bindings present in every environment, no `vars`).
- The apex is the canonical origin; `www` redirects to it with a `301`, worker-side.
- **Production and staging are separate Supabase projects** (the pair the Free plan affords —
  `references/operate.md` §7 ADR-0012): pending migrations are applied to staging first, and only
  then to production, so schema changes never first touch production. The **function set is promoted
  the same way** — deployed to the staging project and exercised there before it is deployed to the
  production project — so a function reaches production only after it has run against staging (§3,
  §6). Edge functions are **never part of the Worker deploy**: they ship through their own
  owner-gated workflow (`edge-functions.yml`, §3). Treat every production edge-function deploy as a
  production change. **The same migration and the same
  function artifact are promoted through both environments** — there is no environment-specific
  build, so staging exercises exactly what production will run.
- **Each environment has its own credentials and configuration.** Because staging and production are
  two Supabase projects, the database, the Auth/JWT issuer, the storage buckets and the edge
  functions are per-environment — and so is every secret: its own `SUPABASE_SERVICE_ROLE_KEY`, its
  own webhook credential, its own SI provider key and its own Turnstile site and secret keys. A
  compromised staging credential reaches staging resources only. Development is the local Supabase
  stack (`references/operate.md` §7 ADR-0012) — two hosted projects, not three.
- **Staging data is synthetic or anonymized — never real user content.** The staging project is
  seeded from a sanitized production-like dump (§6), so no production row reaches it unmasked.
- Custom domains and TLS: with the domain on Cloudflare DNS, add apex and `www` under the Worker's
  **Settings → Domains & Routes → Custom domain**; Cloudflare provisions DNS and TLS automatically.

## 3. Workflows

All live under `.github/workflows/`. Toolchain installs and pins live in one place,
`.github/ci/setup.sh`; Worker secrets are pushed by one script, `.github/ci/worker-secrets.sh`
(`check` before anything is built, `push` after the Worker exists). Every job runs under
`permissions: contents: read` unless it needs more, and every third-party action is pinned to a full
commit SHA (§5).

| Workflow | Trigger | Does |
|---|---|---|
| `ci.yml` | push, pull request | the quality gate: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (unit, golden and contract tests), the islands' `node --test`, performance budgets (`budgets.json`), then the full build (§4), a secret scan of the build output, and `wrangler deploy --dry-run` for **both** targets plus `xtask verify-built-worker` — the fail-closed SSR smoke with placeholder public env |
| `security.yml` | push, pull request, weekly schedule, manual | `gitleaks` over git history, `cargo-deny` (advisories, licences, sources), `semgrep` with the vendored rules, `zizmor` over the workflows; all SHA-pinned, all fail-closed |
| `deploy.yml` | staging: push to deploy branch; production: `workflow_dispatch` | the **Worker-only** two-target deploy below |
| `rollback.yml` | manual (`workflow_dispatch`) | restores the recorded previous **Worker** version (`wrangler rollback`); edge functions are rolled back by the separate step in §7 |
| `edge-functions.yml` | manual (`workflow_dispatch`), `target: staging|production`, protected environment per target | the **owner-gated** edge-function deploy (`scripts/deploy-edge-functions.sh`); never triggered by `deploy.yml` |
| `apply-migration.yml` | manual (`workflow_dispatch`) against the protected `production` environment | applies committed migrations to the staging project first, then to the linked production project — the workflow form of `supabase db push` (§6). `environment: production` (required reviewers, branch restricted to the deploy branch) so no unguarded dispatch can reshape production; the job ends with the post-migration check (§6) |
| `backup.yml` | scheduled (`cron`, daily) and manual | the database dump plus the `kb-images` export, uploaded to the off-platform destination under the tiered retention — the policy is in `references/operate.md` §3 |

There is **no preview-URL-per-branch workflow**: a build-validation surface that is not staging tends
to become a second, unreviewed target. Staging is always the one persistent preview worker.

Treat `ci.yml` and `security.yml` as the always-on validation block that must be green before either
target moves.

`deploy.yml` in full:

- **Staging job** — auto on push to the deploy branch, docs-only paths ignored: toolchain setup;
  deploy-input check (`worker-secrets.sh check`, KV id present — fails before anything is built);
  `xtask build`; `worker-build --release`; `xtask deploy-config preview`; `wrangler deploy --dry-run`;
  `wrangler deploy` to the persistent preview worker (workers.dev, `noindex`); Worker secrets
  (`worker-secrets.sh push`, after the deploy — Wrangler cannot set a secret on a script that does not
  exist yet); live smoke (`xtask smoke-test-live`, `EXPECT_NOINDEX=true`); blue/green parity against
  production (`scripts/verify-public-parity.mjs`, run after the deploy).
- **Production job** — `workflow_dispatch` against the protected `production` environment (branch
  restriction to the deploy branch): the same build; `xtask deploy-config prod`; `wrangler deploy` to
  the custom domains (apex + `www`, `www` 301 to apex worker-side); Worker secrets; live smoke; the
  **read-only** `xtask verify-cors-live` and `xtask verify-edge-ingress`; the human browser checklist.
  Build provenance for the Worker bundle is attested in this job.
- **Concurrency:** one group per target, `cancel-in-progress: false` — a queued deploy waits, it never
  kills a running one halfway through an upload.
- **Worker deploy never changes Supabase.** No `supabase secrets set`, no function deploy, no
  migration, in either job; the CI steps only *read* (an ADR-recorded exception that puts the service-role key in the Worker resolves it read-only when
  it is not stored) and *probe*. Edge functions, migrations and Supabase secrets are owner decisions
  with their own steps (§6, §7, `edge-functions.yml`).
- **Order when functions change as well — the Worker first.** Every browser-reachable edge function
  verifies the Worker's ingress credential as its first statement and fails closed
  (`references/secure.md` §7, Ingress). The Worker must therefore already hold the ingress secret (pushed by
  its deploy) before a function release that requires it; the same value must be set on the Supabase
  side by the owner. Deploying the functions first makes every browser call `401`.
  `xtask verify-edge-ingress` fails the production job if a proxied function rejects the Worker's
  credential.
- A **docs-only** push skips deploy on both targets.

## 4. Script contracts

Build and verification tooling is Rust (`xtask`) plus a few shell and Node helpers. Write each to its contract; names, flags and env vars are exact. The
`xtask` subcommands run as `cargo run --locked -q -p xtask -- <name>`.

### `xtask build`
- Writes `dist/site/**` (hashed, minified CSS/JS/fonts and the static files) and
  `dist/asset-paths.rs`, which the Worker's `build.rs` embeds. **Order is load-bearing: assets first,
  then `worker-build --release`**, because the hashed URLs are compiled into the Worker.
- Fails on a broken class contract, a missing asset, an inline script without a CSP hash, or an
  asset over its budget. Never hand-edit `dist/`.

### `xtask deploy-config <preview|prod>`
- Writes `wrangler.deploy.json` (git-ignored) from `wrangler.jsonc`: pre-built `main`, the real KV
  namespace id from `CONTENT_VERSION_KV_ID`, the target name and routes.
- `preview`: workers.dev hostname, `noindex`, `*-preview` worker name. `prod`: `workers_dev=false`,
  custom domains (apex + `www`).
- Exit codes: `0` written, `2` unknown target, missing `CONTENT_VERSION_KV_ID` or unreadable base
  config. A placeholder KV id fails closed.

### `xtask smoke-test-live`
- Env: `BASE_URL`; optional `EXPECT_NOINDEX=true`, optional `ALIAS_URL`.
- Asserts every route in the core route list returns `200` **with the full security-header set**,
  including `frame-ancestors` in the CSP, and the error responses (`404`) carry them too.
- When `EXPECT_NOINDEX=true`, also asserts `x-robots-tag: noindex`.
- Exit codes: `0` pass, `1` fail, `2` missing env.
- A zone in a "challenge every non-browser request" mode answers the smoke test with a `403`
  challenge page; lower the zone's security level for the deploy window or allow-list the runner —
  never weaken the check.

### `scripts/verify-public-parity.mjs`
- Env: `BLUE_URL` (default: production) and `GREEN_URL` (the candidate target).
- Fetches the sitemap routes on both and compares title, canonical, `h1`, headers and the Markdown
  twin.
- Skips routes absent in either environment (e.g. `/admin`, `/auth`).
- Exit codes: `0` parity, `1` mismatch, `2` missing env. Tolerate **only** the CDN bot-challenge
  signature on the blue side (warning); genuine drift still fails.

### `xtask verify-cors-live`
- Per-edge-function live CORS check against the committed allowlist.
- Also asserts the Turnstile allow-header state: absent on `chat` / `analyze-jd`, present on
  `generate-cv`.
- Exit codes: `0` pass, `1` fail, `2` missing env.
- A non-zero exit **fails the deploy job** — it is a required step in `deploy.yml`, never a
  warning the deploy can shrug off. Read-only: it probes, it never writes to Supabase.

### `xtask verify-edge-ingress`
- Calls every proxied edge function through the Worker and asserts none rejects the Worker's ingress
  credential. The probed list is read from the Worker's own allow-list. Read-only.
- Exit codes: `0` pass, `1` fail, `2` missing env.

### `xtask verify-built-worker`
- Wrangler test harness over the built Worker (runs in `ci.yml`).
- Health endpoint must return `200` with `application/health+json` and body `{"status":"pass"}`.
- SSR must **fail closed** when Supabase is unreachable — `5xx`, no stale content. CI proves it by
  passing an RFC-reserved `.invalid` host as the Supabase URL.

### `.github/ci/worker-secrets.sh <check|push <config>>`
- `check`: no network, no writes — refuses early when a required input is missing.
- `push`: validates **every** value before the first `wrangler secret put`, so a failure never leaves a
  half-provisioned Worker. Secret values go in on stdin and are never echoed. bash 3.2 compatible.
- Inputs: the ingress secret, the Turnstile secret key, the Supabase URL and publishable key (the
  Worker reads them at runtime — `wrangler.jsonc` has no `vars`), the optional cache-purge HMAC secret.

### `scripts/deploy-edge-functions.sh` (run only by `edge-functions.yml` or by the owner)
- Loops `supabase/functions/*/index.ts`; skips `_shared`.
- Target: the project the dispatch names — the **staging project** first, the **production project**
  only after the staged functions were exercised (§2).
- Deploys each function with `--no-verify-jwt` (every function authenticates by other means).
- Idempotent: re-running deploys the same functions without side effects.
- Records what it deployed: each function's source hash and the bundle id, written to the release
  manifest (§7). A function that is not in the manifest was not part of the release.
- Oversized bundle (`413`) → **fail the whole run**. A release in which one function kept the old
  code is an inconsistent deployment, so size-check bundles before production, fix the function, and
  re-run — never continue with a warning.

## 5. Auth and secrets

Repo **Settings → Secrets and variables → Actions**:

| Name | Kind | Value / permission |
|---|---|---|
| `CLOUDFLARE_API_TOKEN` | secret | Cloudflare API token: `Account > Workers Scripts > Edit` + `Zone > Workers Routes > Edit` + `Account > Workers KV Storage > Edit` (content-version namespaces) |
| `CLOUDFLARE_ACCOUNT_ID` | variable | Cloudflare account id — workflows read `vars.*` |
| `CONTENT_VERSION_KV_ID_PREVIEW`, `CONTENT_VERSION_KV_ID_PROD` | variables | ids of the two `CONTENT_VERSION` KV namespaces; not secret. A deploy without them stops before anything is uploaded |
| `INGRESS_SECRET`, `TURNSTILE_SECRET_KEY` | secrets, per environment | required Worker secrets, pushed by `worker-secrets.sh` after the deploy |
| `CONTENT_VERSION_HMAC_SECRET` | secret, per environment | signs the cache-purge endpoint (`references/secure.md` §2 item 24); without it the endpoint answers `503` and cache entries simply expire by TTL |
| `SUPABASE_ACCESS_TOKEN` | secret | a fresh Supabase PAT (dashboard → avatar → Account settings → Access Tokens → Generate new token) — used by `edge-functions.yml`, `apply-migration.yml` and, only under an ADR-recorded exception, the read-only service-role fallback |

- **Jobs fail fast when a secret or variable is missing.** No fallback default, no "probably fine".
- Environments: `staging` (unprotected) and `production` (required reviewers, branch restriction to
  the deploy branch). `edge-functions.yml` and `apply-migration.yml` use the protected environment of
  the target they touch.
- Local `wrangler login` OAuth is a **fallback only**; CI uses the tokens.
- **Never commit a token.** No token, key or connection string in the repo, in a
  build input, in `dist/` or in any `ad-home/` record: the Worker has no build-time variables and
  reads its configuration at runtime. Server-side secrets live in Worker secrets (`wrangler secret
  put`, via `worker-secrets.sh`) or Supabase function secrets (`supabase secrets set`, an owner step);
  the same ingress value sits on both sides (`references/secure.md`). CI scans the built Worker and
  `dist/site` with `gitleaks`.
- **PAT churn:** `SUPABASE_ACCESS_TOKEN` is rotated on the twice-yearly schedule as well as on
  suspicion (`references/operate.md` §6); when deploys start failing with auth errors, refresh it
  from the dashboard.
- MFA is required on every account that can deploy or hold secrets (GitHub, Cloudflare, Supabase,
  DeepSeek) — phishing-resistant (passkey or security key) on those accounts, per
  `references/secure.md` §2 item 13.
- **Prefer short-lived, federated credentials over stored secrets** wherever the platform supports
  them — GitHub Actions OIDC into Cloudflare (and Supabase where it offers a workload-identity
  exchange) — so no deploy secret outlives the job. Where a provider offers only a long-lived token,
  the rest of this section applies (scope, scheduled rotation, out-of-workflow alerts).
- **The tokens are long-lived, so treat them as compromised-by-default**: scope each to the one
  project, environment and API surface it needs (no account-wide tokens), rotate them on a schedule
  as well as on suspicion (`references/operate.md` §6), and alert on any use outside the approved
  workflows — a token that acts at an unexpected hour is a finding.
- **Pull-request workflows never see deployment secrets.** The `production` environment holds them;
  a PR-triggered job runs without that environment, so a malicious PR cannot read a token by
  editing a workflow.
- **Every third-party action is pinned to a full commit SHA**, never a tag or a branch: a moved tag
  is a supply-chain path into the deploy (`references/secure.md` §2 item 12).

## 6. Migrations

**Deploy workflows never apply migrations.** `deploy.yml` ships the Worker; it does not touch the
database or any other Supabase resource. The database and its migrations are owned by `references/schema/` (`seeds.md`, source
§11), applied through `apply-migration.yml`, `supabase db push`, the Management API
or the dashboard SQL editor.

Ordering — and why it is not negotiable:

1. Apply pending migrations to the staging project first, then to the linked production project.
2. Only then deploy the schema-dependent Worker change.

The Worker reads the schema at request time; a Worker that expects a new column, view or RPC would
otherwise go live against a database that does not have it yet. Applying first also keeps the old
Worker valid during the window before the new one is live. **If a change depends on schema, the
migration is the first step of that deploy, not a follow-up.**

- Migrations are committed under `supabase/migrations/` with timestamped names
  (`YYYYMMDDHHMMSS_description.sql`) and are the single source of truth for the schema.
- RLS is enabled in the same migration that creates a table — never later (`references/secure.md`).
- The migration gate itself (RLS enumeration, anon read/write, admin CRUD, storage, signup domain,
  `check_rate_limit`) is `DATABASE_SCHEMA.md` §11.
- `apply-migration.yml` is dispatch-guarded: it runs only against the protected `production`
  environment (required reviewers, branch restricted to the deploy branch), so no unguarded manual
  dispatch can reshape the live database.
- The job is not done when the migration applies. It ends with the **post-migration check**:
  `supabase migration list` shows no pending migration, the live smoke passes on production
  (`xtask smoke-test-live`), and the run is recorded (`references/state-layout.md`). A
  migration whose check fails is a failed deploy — roll the schema change back with a follow-up
  migration, never by handing the Worker a half-applied schema.
- **Before applying, not after:** take a verified backup (`references/operate.md` §3) and record its
  location in the run report; lint the migration and diff the policies it changes against the
  current definitions, so an unintended grant or policy change is visible before it runs; and state
  the expected lock duration and execution time for anything that rewrites a table. A migration that
  cannot be described in those terms is not ready to apply.
- **Compatibility is tested in both directions on a restore of production** where the change is not
  purely additive: the migration runs against the staging project seeded from a sanitized dump, then
  the previous application version is exercised against the migrated schema. Destructive or breaking
  changes use **expand-and-contract** — add, deploy, migrate data, deploy, then remove — so no
  release requires every component to change at once.
- **Production and staging are separate Supabase projects** (the pair the Free plan affords —
  `references/operate.md` §7 ADR-0012): pending migrations are applied to staging first, and only
  then to production, so schema changes never first touch production.

## 7. Rollback

- **Record the rollback before every production deploy.** The run report carries the version id
  currently live and the restore command; that record is what makes the deploy reversible
  (`references/state-layout.md`).
- `rollback.yml` restores the **Worker** to the recorded previous version (`wrangler rollback`, by
  worker name, with the API token) — the Worker-level undo of a bad deploy. Static assets and the
  Worker roll back together, because the assets are bound to the version.
- What it does **not** restore: **database migrations**, which deploy workflows never apply and a
  Worker rollback does not reverse — recover data from the `supabase db dump` backup instead — and
  the **edge functions**, which are a separate owner-gated step: step 3 below re-deploys the previous
  release's function set from the release manifest.
- A rollback is a deploy: after it, run the live smoke on the affected target and record the run
  like any other.

The rollback runbook, in order:

1. Identify the last known-good Worker version id recorded in the run report of the last good deploy
   (`references/state-layout.md`).
2. Dispatch `rollback.yml` with that version id against the protected `production` environment.
3. If the release also changed edge functions, **ask the owner** to dispatch `edge-functions.yml` at
   the previous release's commit: it reads the previous per-function source hashes from the run
   report and re-deploys that exact set. It is a lookup, not an archaeology exercise. A release whose
   manifest is missing a function hash cannot be rolled back and does not ship. Keep the Worker's
   ingress secret unchanged across the pair, or the two halves reject each other.
4. Run the live smoke on the affected target (`xtask smoke-test-live`; `EXPECT_NOINDEX=true`
   on staging) and the parity check against the other target.
5. Record the run; state plainly which of the two things a rollback did not undo (database
   migrations, the DNS/domain configuration).

**Declare the rollback successful only after step 4 passes.** If the smoke still fails, the site is
down: go to `references/operate.md` §8 (Recovery) rather than rolling further back — stacking
versions is how a small failure becomes an unexplained one.

**The release manifest** is what makes a rollback possible. Before a production deploy, write into
the run report: the Worker version id, the **source hash and bundle id of every edge function**
deployed by that release, the migration versions applied with it, and the previous release's values
for the same fields. Then a rollback is a lookup, not an archaeology exercise — and the same
manifest is what a roll-forward uses when the honest fix is forward, not backward (§6's
expand-and-contract is what makes roll-forward the normal path).

**Edge functions are versioned in the repository, not by the platform.** Keep the deployed function
source for each release (a tag or a manifest entry pointing at the commit is enough): that retained
source is what the function rollback reads, so re-deploying the previous function set (the
owner-gated `edge-functions.yml`, §7 step 3) is a lookup, not an archaeology exercise.

## 8. Deploy gates

Nothing reaches a target whose gates are not green. The security-side gates are owned by
`references/secure.md`; this table is the deploy subset.

| Gate | Before staging | Before production |
|---|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (incl. golden and contract tests), islands `node --test`, performance budgets green (`ci.yml`) | ✓ | ✓ |
| Full build, `wrangler deploy --dry-run` for both targets + built-Worker fail-closed SSR smoke with placeholder env (`ci.yml`) | ✓ | ✓ |
| `gitleaks`, `cargo-deny`, `semgrep`, `zizmor` green (`security.yml`) | ✓ | ✓ |
| Pending migrations applied (§6) — required when the change is schema-dependent | ✓ | ✓ |
| Live smoke: every core route `200`, and `noindex` on staging (`xtask smoke-test-live`) | ✓ | ✓ |
| Live security-header assertion: `frame-ancestors` present on every route including the error responses (5xx/404) (`references/secure.md` §5) | ✓ | ✓ |
| Blue/green parity against production (`scripts/verify-public-parity.mjs`) | ✓ | ✓ |
| Recorded rollback: previous version id + restore command in the run report (§7) | — | ✓ |
| Final RLS audit (`DATABASE_SCHEMA.md` §12 A–H), the service-role auth test for every endpoint (`references/secure.md` §3 item 7, §5), independent security review, backups configured and one restore tested | — | ✓ |
| Live CORS check (`xtask verify-cors-live`) and ingress check (`xtask verify-edge-ingress`) — exit 0 required; exit 1 or 2 blocks the deploy | — | ✓ |
| Acceptance register current — no expired critical acceptance (`references/operate.md` §7, `references/assurance.md` §3) | — | ✓ |
| Synthetic availability check configured and firing (`references/secure.md` §2 item 22) | — | ✓ |
| Owner gate: go live publicly (`AGENTS.md` §4, gate 3) — explicit yes | — | ✓ |
| Human browser checklist: Turnstile widget, rich-text editor image flow, admin CRUD, CV download on desktop + mobile, a no-JavaScript pass over the public pages, cold-load anchor check (open each advertised #anchor in a fresh tab and confirm it lands without scrolling) | — | ✓ |

- A failed gate stops the deploy. Fix it or report it; never proceed and mention it later.
