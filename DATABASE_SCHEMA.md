# Database Schema Reference

Complete, implementation-ready schema for the interactive portfolio.

Target: **Supabase (Postgres 15+, free tier)**, applied via committed SQL
migrations (`supabase/migrations/NNNN_*.sql`) and pushed with
`supabase db push`. The Supabase CLI links the local repo to the remote
project; migrations are the single source of truth for the schema. Deploy
workflows never apply migrations — apply pending migrations **before**
deploying schema-dependent changes.

Security model in one paragraph: the site reads through **public read-only
views + read RPCs**, never base tables. Base tables are RLS-enabled and locked
to the admin role for writes; anonymous clients get column-restricted access
only through the view layer. All writes happen with the service role (edge
functions) or an authenticated admin JWT through `is_admin()`-gated policies.
Private/sensitive columns never leave the view layer.

The anon read surface is **views-only**. The CV singleton
(`cv_settings`) and the three public registries (`site_sections`, `fun_links`, `holiday_banners`)
read through `*_public` views like every other public surface, so `cv_settings.creation_prompt`
never leaves the view layer, a registry column added later is not public by default, and `anon`
holds `SELECT` on **no base table at all**. Everything else in this document — tables, columns,
functions, triggers, policies, buckets and seeds — is the schema validated against the reference
project.

---

## 1. Roles and the access model

| Role | What it can do |
|---|---|
| `anon` | `SELECT` on `public.*_public` views only — including `cv_settings_public` and the three registry views (`site_sections_public`, `fun_links_public`, `holiday_banners_public`); `EXECUTE` on `public.get_public_*` RPCs. **No direct base-table access at all**, no writes anywhere. |
| `authenticated` | Everything `anon` has, plus admin operations gated by `is_admin()`: full CRUD on base tables, Storage writes to `kb-images`. Non-admin `authenticated` sessions get the same as `anon` (plus admin-panel login). |
| `service_role` | Bypasses RLS. Used exclusively by edge functions (chat, analyze-jd, generate-cv, abuse-alert, ...). Explicit grants per the access matrix (§9). |

Admin identification: `public.is_admin()` returns
`(auth.jwt() -> 'app_metadata' ->> 'role') = 'admin'` **and** `auth.uid()` is present in the
immutable user-id allowlist below. The admin user is
created manually in Supabase Auth (email/password); set `role: "admin"` in
their `app_metadata` (Dashboard → Authentication → Users → user → edit
metadata, or SQL). **Public signup is disabled** (`[auth] enable_signup = false`); the single
administrator is provisioned by hand (Dashboard → Authentication → Users, or an
invite), and the privileged path is an **immutable user-id allowlist** checked
next to `is_admin()`. The allowlist is a deny-by-default row set:
`private.admin_allowlist` holds one row per administrator (`user_id uuid primary key`), has RLS
enabled, carries no grant to `anon`, `authenticated` or `public`, and no
`INSERT`/`UPDATE`/`DELETE` path exists for `authenticated`, so only a reviewed migration can change
it; `is_admin()`'s companion check reads it, which is why a `role` claim alone — or a dashboard
role edit — does not open the privileged path. Domain restriction is defence in depth for the day signup is
re-enabled, not the control: a `BEFORE INSERT` trigger on `auth.users`
(`public.check_email_domain`) plus the Supabase auth hook
`public.hook_restrict_signup_by_email_domain(event jsonb)` reject any email not
matching `<your-domain>` (reference: `@<your-domain>`). Both must be granted
`EXECUTE` to `supabase_auth_admin` and revoked from
`public`/`anon`/`authenticated`. Every account creation and every
`app_metadata.role` change is an alerting event (`references/operate.md` §4.1).

Conventions:

- Every table: `id uuid primary key default gen_random_uuid()` unless noted;
  `created_at`/`updated_at timestamptz not null default now()`.
- `updated_at` maintained by the `public.set_updated_at()` trigger function on
  tables that are edited (content, site content, banners, links, sections, CV
  settings).
- Public surface = view per table named `<table>_public`, always
  `WITH (security_invoker = on, security_barrier = true)`, selecting only
  publishable columns, from `private.api_<table>` views (see §5).
- Row-level `publish_status`/`is_active`/`is_visible`/`is_public` flags drive
  what the public surface shows; the site never renders non-published rows.

---

## 2. Tables

### 2.1 Profile domain

> **Population:** the profile tables are NOT seeded by migrations in the
> reference — enter them through the admin panel (or a one-off seed
> migration): the singleton `candidate_profile` row, `experiences`,
> `skills`, `gaps_weaknesses`, `recommendations`, the private SI-context
> tables (`values_culture`, `faq_responses`, `si_instructions`) and the
> `cv_settings` singleton. The homepage, SI chat/JD analysis and CV
> generation all read from these — nothing renders until they hold data.

#### `public.candidate_profile` — single-row persona profile

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | default `gen_random_uuid()` |
| `created_at`, `updated_at` | timestamptz NOT NULL | default `now()` |
| `name` | text NOT NULL | |
| `email` | text | admin-visible only (never in views) |
| `phone` | text | admin-visible only (never in views) |
| `title` | text | headline / role |
| `target_titles` | text[] | default `'{}'` |
| `target_company_stages` | text[] | default `'{}'` (e.g. seed, growth, enterprise) |
| `elevator_pitch` | text | |
| `career_narrative` | text | |
| `looking_for` | text | |
| `not_looking_for` | text | |
| `management_style` | text | |
| `work_style` | text | |
| `salary_min`, `salary_max` | integer | |
| `availability_status` | text | |
| `availability_date` | date | |
| `location` | text | |
| `remote_preference` | text | |
| `github_url`, `linkedin_url`, `twitter_url` | text | `linkedin_url` and `profile_image_url` are the only URLs projected publicly |
| `profile_image_url` | text | absolute HTTPS URL (required for `og:image`), portrait; a public `kb-images` object URL satisfies this. Feeds the visible spotlight image and `og:image` / `Person.image` |

> **Social image — future override (not in this schema):** `profile_image_url` is used directly for
> the visible spotlight image, `og:image` and JSON-LD `Person.image`. A purpose-built 1200x630 social
> card could later be added as a separate override column; this schema deliberately adds the
> portrait column only.

#### `public.experiences` — work history

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `candidate_id` | uuid NOT NULL | FK → `candidate_profile(id)` ON DELETE CASCADE |
| `created_at` | timestamptz NOT NULL | |
| `company_name` | text NOT NULL | |
| `title` | text NOT NULL | |
| `title_progression` | text | |
| `start_date`, `end_date` | date | |
| `is_current` | boolean NOT NULL | default `false` |
| `bullet_points` | text[] | default `'{}'` |
| `why_joined`, `why_left` | text | private (never public) |
| `actual_contributions` | text | private |
| `proudest_achievement` | text | private |
| `would_do_differently` | text | private |
| `challenges_faced`, `lessons_learned` | text | private |
| `manager_would_say`, `reports_would_say` | text | private |
| `quantified_impact` | jsonb | default `'{}'` |
| `display_order` | integer NOT NULL | default `0` |

Indexes: `experiences_candidate_id_idx (candidate_id)`;
`experiences_public_start_idx (start_date desc nulls last)`.

#### `public.skills` — skills matrix (strong / moderate / gap)

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `candidate_id` | uuid NOT NULL | FK → `candidate_profile(id)` ON DELETE CASCADE |
| `created_at` | timestamptz NOT NULL | |
| `skill_name` | text NOT NULL | |
| `category` | text NOT NULL | CHECK `in ('strong','moderate','gap')` |
| `self_rating` | integer | CHECK between 1 and 5 |
| `evidence` | text | private |
| `honest_notes` | text | private |
| `years_experience` | integer | |
| `last_used` | date | |

Indexes: `skills_candidate_id_idx (candidate_id)`;
`skills_public_category_idx (category, skill_name)`.

#### `public.gaps_weaknesses` — honest gap framing

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `candidate_id` | uuid NOT NULL | FK → `candidate_profile(id)` ON DELETE CASCADE |
| `created_at` | timestamptz NOT NULL | |
| `gap_type` | text NOT NULL | CHECK `in ('skill','experience','environment','role_type')` |
| `description` | text NOT NULL | |
| `why_its_a_gap` | text | private |
| `interest_in_learning` | boolean NOT NULL | default `false` |

Index: `gaps_weaknesses_candidate_id_idx (candidate_id)`.

#### `public.values_culture` — what matters at work (SI context, private)

`id`, `candidate_id` (FK, cascade), `created_at`, `must_haves`,
`dealbreakers`, `management_style_preferences`, `team_size_preferences`,
`how_handle_conflict`, `how_handle_ambiguity`, `how_handle_failure` — all
text. Index: `values_culture_candidate_id_idx (candidate_id)`.
**Never exposed publicly** (no `*_public` view; feeds the SI chat context).

#### `public.faq_responses` — FAQ for the SI chat (private)

`id`, `candidate_id` (FK, cascade), `created_at`, `question` (text NOT NULL),
`answer` (text NOT NULL), `is_common_question` (boolean default `false`),
`labels` (text[] default `'{}'`). Index: `faq_responses_candidate_id_idx
(candidate_id)`. Not exposed publicly.

#### `public.si_instructions` — honesty/tone/boundaries rules for the SI (private)

`id`, `candidate_id` (FK, cascade), `created_at`, `instruction_type` (text
NOT NULL, CHECK `in ('honesty','tone','boundaries')`), `instruction` (text
NOT NULL), `priority` (integer default `0`). Index:
`si_instructions_candidate_id_idx (candidate_id)`. Not exposed publicly.

#### `public.recommendations` — testimonials

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `candidate_id` | uuid NOT NULL | FK → `candidate_profile(id)` ON DELETE CASCADE |
| `recommender_name` | text NOT NULL | |
| `recommender_title` | text NOT NULL | |
| `recommender_company` | text NOT NULL | |
| `recommendation_text` | text NOT NULL | original (reference: Polish) |
| `recommendation_text_en` | text | English translation, drafted by the `translate-recommendation` edge function and written with `translation_reviewed = false`; the view serves it only once an admin has reviewed it |
| `translation_reviewed` | boolean NOT NULL | default `false`; set `true` by the admin ("confirm translation") — an unreviewed machine translation is never served publicly |
| `tags` | text[] | default `'{}'` |
| `is_public` | boolean NOT NULL | default `true` |
| `display_order` | integer NOT NULL | default `0` |
| `created_at` | timestamptz NOT NULL | |

Indexes: `recommendations_candidate_id_idx (candidate_id)`;
`recommendations_public_order_idx (display_order) WHERE is_public = true`.

### 2.2 Content / knowledge-base domain

#### `public.content_collections` — hub containers

| Column | Type | Notes |
|---|---|---|
| `key` | text PK | e.g. `services`, `expertise`, `articles`, `experience`, `certifications`, `technologies`, `speaking`, `glossary`, `resources` |
| `base` | text NOT NULL | URL path segment (equals `key` in the reference) |
| `sort_order` | integer NOT NULL | default `0` |
| `publish_status` | text NOT NULL | default `'published'` (`draft`/`published`) |
| `hub` | jsonb NOT NULL | default `'{}'`; keys: `h1`, `description` |
| `created_at`, `updated_at` | timestamptz NOT NULL | |

Partial index: `content_collections_public_order_idx (sort_order) WHERE
publish_status = 'published'`. Trigger: `set_updated_at`.

#### `public.content_docs` — knowledge-base documents

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `collection_key` | text NOT NULL | FK → `content_collections(key)` ON DELETE CASCADE |
| `slug` | text NOT NULL | unique per collection: `UNIQUE (collection_key, slug)` |
| `sort_order` | integer NOT NULL | default `0` |
| `publish_status` | text NOT NULL | default `'published'` |
| `doc` | jsonb NOT NULL | default `'{}'`; the whole document — see ContentDoc shape (§6) |
| `created_at`, `updated_at` | timestamptz NOT NULL | |

Indexes: `content_docs_collection_idx (collection_key, sort_order)`;
`content_docs_public_collection_order_idx (collection_key, sort_order) WHERE
publish_status = 'published'`;
`content_docs_public_route_idx (collection_key, slug) WHERE publish_status =
'published'`; `content_docs_public_related_idx gin ((doc -> 'related')) WHERE
publish_status = 'published'`; `content_docs_public_tags_idx gin ((doc ->
'tags')) WHERE publish_status = 'published'`. Trigger: `set_updated_at`.

#### `public.site_content` — editable UI text values

| Column | Type | Notes |
|---|---|---|
| `key` | text PK | e.g. `spotlight.name`, `disclaimer.text`, `footer.contact` |
| `group_name` | text NOT NULL | default `'general'` |
| `label` | text NOT NULL | default `''` (admin UI label) |
| `notes` | text | |
| `value` | text NOT NULL | default `''` |
| `publish_status` | text NOT NULL | default `'published'` |
| `sort_order` | integer NOT NULL | default `0` |
| `created_at`, `updated_at` | timestamptz NOT NULL | |

Partial index: `site_content_public_order_idx (sort_order) WHERE publish_status =
'published'`. Trigger: `set_updated_at`.

#### `public.site_sections` — homepage section registry

`id` (uuid PK), `section_key` (text NOT NULL UNIQUE), `label` (text NOT
NULL), `description` (text default `''`), `is_visible` (boolean default
`true`), `display_order` (integer default `0`), `created_at`, `updated_at`.
Partial index: `site_sections_visible_order_idx (display_order) WHERE
is_visible = true`. Trigger: `set_updated_at`. Seed rows (adapt wording):
`spotlight`, `experience`, `skills`, `jd`, `testimonials`, `transparency`,
`disclaimer`, `footer`, `fun`.

#### `public.fun_links` — just-for-fun links

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `href` | text NOT NULL | |
| `title` | text NOT NULL | |
| `description` | text NOT NULL | default `''` |
| `tag` | text NOT NULL | default `''` |
| `icon` | text NOT NULL | default `'terminal'` (icon key from the icon set) |
| `is_active` | boolean NOT NULL | default `true` |
| `display_order` | integer NOT NULL | default `0` |
| `created_at`, `updated_at` | timestamptz NOT NULL | |

Partial index: `fun_links_active_order_idx (display_order) WHERE is_active =
true`. Trigger: `set_updated_at`.

#### `public.holiday_banners` — recurring seasonal banners

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `banner_key` | text NOT NULL UNIQUE | e.g. `newyear`, `christmas`, `sysadmin-day` |
| `emoji` | text NOT NULL | default `'🎉'` |
| `message` | text NOT NULL | |
| `gradient_from`, `gradient_via`, `gradient_to` | text NOT NULL | HSL triplets, default `'210 60% 30%'` / `'225 50% 35%'` / `'240 60% 30%'` |
| `particles` | text[] NOT NULL | default `ARRAY['✨','🎉','⭐']` |
| `dismiss_animation` | text NOT NULL | default `'burst'` (`burst`/`fade`/`confetti`) |
| `start_date`, `end_date` | date NOT NULL | active window |
| `is_active` | boolean NOT NULL | default `true` |
| `display_order` | integer NOT NULL | default `0` |
| `created_at`, `updated_at` | timestamptz NOT NULL | |

Partial index: `holiday_banners_active_window_idx (start_date, end_date,
display_order) WHERE is_active = true`. Trigger: `set_updated_at`. Seed rows
live in the migrations (New Year, HR Day, Christmas, System Administrator
Day, Programmer Day, Computer Security Day, Password Day, Safer Internet
Day, ...) — adapt dates to your persona.

### 2.3 SI / cache / operations domain

#### `public.rate_limits` — per-IP per-function sliding windows

`id` (uuid PK), `ip_address` (text NOT NULL), `function_name` (text NOT
NULL), `window_start` (timestamptz NOT NULL default `now()`), `call_count`
(integer NOT NULL default `1`). Indexes: `idx_rate_limits_lookup (ip_address,
function_name, window_start)` for the per-IP window count, and
**`idx_rate_limits_window_start (window_start)`** for the retention sweep —
a predicate on the trailing column of a composite index cannot use it, so
without its own index every sweep reads the whole table. RLS: deny-all, service role only (written by
the SECURITY DEFINER function). Rows older than **1 hour** are deleted inside
`check_rate_limit` and by an hourly `pg_cron` job (GDPR data minimization).

#### `public.chat_response_cache` — SI chat response cache

`id` (uuid PK), `question_hash` (text NOT NULL UNIQUE),
**`normalized_question` (text NOT NULL)** — `normalize_cache_question(question)`, written by
`set_chat_cache` so the exact-normalized-text lookup step is an index probe rather than a scan over
the cache; `question` (text NOT
NULL), `si_response` (text NOT NULL), `cache_version` (text NOT NULL — model id,
system-prompt hash, context hash, content version and policy version concatenated),
`created_at` (timestamptz NOT NULL default `now()`). Indexes: the UNIQUE on `question_hash`;
`chat_response_cache_norm_idx (normalized_question)`; and
**`chat_response_cache_created_at_idx (created_at)`** for the 48h TTL sweep, which runs inside
`set_chat_cache` — a write-path predicate without an index scans the cache on every write. RLS: deny-all; accessed only
via `get_chat_cache` / `set_chat_cache` (service role). TTL 48h.

Cache rules, all enforced in the functions: the lookup key includes
`cache_version`, so a model, prompt, context, content or policy change is a cache miss
rather than a stale answer; a response that trips a safety or leakage check is
**never written** to the cache; `values_culture`, `faq_responses` and
`si_instructions` changes purge the cache (`cache_version` changes with the
context hash, and the `purge_si_caches` trigger below deletes the rows); and a
cache hit is validated exactly like a fresh response, never trusted because it was
cached. The hash is the lookup key, not the raw text: a raw `question` or
`job_description` row is retained only as the cache entry's own content under its stated TTL
(48h for chat, 7 days for JD), so a near-match can be compared by the hybrid fuzzy match in
`get_chat_cache`; no raw user text is kept anywhere else, and `rag_metrics.question_preview`
stays PII-scrubbed and truncated (below).

#### `public.jd_analysis_cache` — job-description analysis cache

`id` (uuid PK), `jd_hash` (text NOT NULL UNIQUE), `job_description` (text NOT
NULL), `analysis_result` (jsonb NOT NULL), `cache_version` (text NOT NULL — the same
model/system-prompt/context/content/policy concatenation as `chat_response_cache`),
`created_at`. Indexes: the UNIQUE on `jd_hash`, and **`jd_analysis_cache_created_at_idx
(created_at)`** for the 7-day TTL sweep, which runs on the write path. RLS: deny-all;
accessed only via `get_jd_cache` / `set_jd_cache` (service role). TTL 7 days. The
version-miss rule is the same: the lookup key includes the version, so a model, prompt,
context, content or policy change is a cache miss rather than a stale analysis, and a
response that trips a safety or leakage check is never written.

#### `public.rag_metrics` — SI usage + abuse-watchdog metrics

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `created_at` | timestamptz NOT NULL | |
| `function_name` | text NOT NULL | `chat`, `analyze-jd`, `generate-cv`, ... |
| `cache_hit` | boolean NOT NULL | default `false` |
| `topics_activated` | text[] | default `'{}'` |
| `prompt_chars` | integer NOT NULL | default `0` |
| `input_tokens`, `output_tokens` | integer | |
| `question_preview` | text | non-identifying preview derived by `insert_rag_metric`: truncated to 100 chars **after** PII scrubbing (email addresses, phone/ID-like digit runs, URLs and their query strings removed); `NULL` when nothing survives the scrub |

Index: `rag_metrics_created_at_idx (created_at)` — one index serves both consumers of this table by
time: the 7-day retention sweep, which runs on **every insert**, and the abuse watchdog's window
aggregates. RLS: deny-all; written by edge functions via `insert_rag_metric` (service
role). Auto-cleanup: rows older than **7 days** deleted on each insert, plus a
daily `pg_cron` sweep (§7). **Raw user text is never stored here** — the
preview is an abuse signal, not a transcript. The minimization rule and its
legal basis are recorded in an ADR.

#### `public.cv_settings` — CV generator configuration (public read)

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `singleton_key` | text NOT NULL UNIQUE | default `'default'` |
| `headline_title`, `subtitle`, `summary` | text NOT NULL | default `''` |
| `achievements` | text[] NOT NULL | default `'{}'` |
| `skills_keywords` | text[] NOT NULL | default `'{}'` |
| `certifications`, `education` | text[] NOT NULL | default `'{}'` |
| `details` | jsonb NOT NULL | default `'{}'` (roles/experience detail) |
| `earlier_note`, `interactive_note`, `banner_note`, `footer_note` | text NOT NULL | default `''` (extra CV sections) |
| `site_url` | text NOT NULL | default `'<your-domain>'` |
| `creation_prompt` | text NOT NULL | default `''` — admin-editable custom rules appended to the `generate-cv` system prompt ("CUSTOM RULES" section); must NOT embed the CV data block (that is appended automatically). **Operator-only: never projected by `cv_settings_public`** |
| `created_at`, `updated_at` | timestamptz NOT NULL | |

RLS: the base table is read only through admin access (`is_admin()` policy +
the `authenticated` grant); the public CV content (the CV is meant to be
publicly downloadable) is served by the `cv_settings_public` view, which omits
`creation_prompt`. `anon` holds **no** grant on the base table. Admin writes.
Trigger: `set_updated_at`; a second `AFTER UPDATE/DELETE` trigger purges
`cv_documents` (§7), so a settings edit cannot serve a stale PDF. `generate-cv`
reads the base table with the **service-role** client (it needs
`creation_prompt`); the browser reads only the view.

#### `public.cv_documents` — generated CV/PDF cache

`id` (uuid PK), `source_hash` (text NOT NULL UNIQUE), `pdf_base64` (text NOT
NULL), `generated_at` (timestamptz NOT NULL default `now()`). Index:
`cv_documents_generated_at_idx (generated_at)` for the 30-day sweep, which otherwise reads the whole
cache — and this table holds base64 PDFs, so a scan is as large as the cache is. RLS: deny-all;
service role only.

`source_hash` is computed over the **whole CV input** — every projected
`cv_settings` column including `creation_prompt`, plus the profile/experience
data the PDF embeds — so any settings or content change produces a new hash and
a cache miss, and a cached PDF is never served for changed input. The
`cv_settings` update trigger purges the cache anyway (§7), and a daily
`pg_cron` sweep drops rows older than 30 days (a regenerable cache, never a
record).

#### `public.admin_audit` — append-only administrative audit trail

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `at` | timestamptz NOT NULL | default `now()` |
| `actor_id` | uuid | `auth.uid()` of the writer; NULL for the service role |
| `actor_email` | text | resolved at write time, for a reader without a Users table |
| `operation` | text NOT NULL | `INSERT` / `UPDATE` / `DELETE` |
| `table_name` | text NOT NULL | the audited table |
| `row_id` | text | primary key of the affected row |
| `request_id` | text | from the calling function's request (never a token or a body) |
| `before_hash`, `after_hash` | text | `md5(row::text)` before and after; NULL on the side that does not exist |

Index: `admin_audit_at_idx (at desc)`. RLS: **no policy for `anon` or
`authenticated`** — the table is read by the admin panel through a
`security definer` RPC guarded by `is_admin()`; rows are written **only** by the
`public.audit_admin_change()` trigger (SECURITY DEFINER), never by a client. No
`UPDATE` or `DELETE` grant exists for any API role, and the trigger raises on an
attempt to modify or delete an existing audit row — so a compromised admin session
can still act, but cannot quietly erase the record of acting. Retention: at least 400 days,
exported off-platform by `references/operate.md` §4.1 before pruning.

`audit_admin_change()` is attached (`AFTER INSERT OR UPDATE OR DELETE ... FOR
EACH ROW`) to every table an administrator can edit: `candidate_profile`,
`experiences`, `skills`, `gaps_weaknesses`, `recommendations`,
`values_culture`, `faq_responses`, `si_instructions`, `content_collections`,
`content_docs`, `site_content`, `site_sections`, `fun_links`,
`holiday_banners`, `cv_settings`. Content hashes only — never a copy of the row,
so the trail is not a second place private data can leak from.

#### `public.abuse_alerts` — abuse-watchdog inbox (admin panel)

`id` (uuid PK), `created_at` (timestamptz NOT NULL default `now()`),
`window_minutes` (integer NOT NULL), `alert_type` (text NOT NULL), `detail`
(text NOT NULL), `acknowledged_at` (timestamptz). Index:
`abuse_alerts_created_at_idx (created_at desc)`. RLS: admin `SELECT`/`UPDATE`
(acknowledge) via `is_admin()`; inserts by the scheduled `abuse-alert` edge
function (service role). Grants: `SELECT, UPDATE` to `authenticated`, `ALL`
to `service_role`, nothing to `anon`.

**`detail` is a summary, not evidence.** It carries counts, thresholds,
window sizes, rates, timestamps and function names only. It never carries
question text, user content, IP addresses, email addresses or any other
identifier — otherwise it would defeat the `rag_metrics` minimization above.
The `abuse-alert` writer builds `detail` from aggregates and rejects (does not
write) anything that does not match that shape.

---

## 3. Public views (`public.*_public`)

All views below are read-only surfaces for the site. They are
`WITH (security_invoker = on, security_barrier = true)` wrappers over the
`private.api_*` views (§5) — the wrapper applies the caller's RLS while the
private view (security barrier) prevents leaking unpublished rows through
leaky joins. The private view is where both the row filter (`publish_status`,
`is_visible`, `is_active`, the banner's active window) and the column pruning
(`cv_settings_public` never projects `creation_prompt`) live; the wrapper adds
no logic of its own. `anon` and `authenticated` get `SELECT`; `service_role` also
gets `SELECT` (edge functions). Writes on views are revoked for all roles.

| View | Projected columns |
|---|---|
| `candidate_profile_public` | `id, name, title, elevator_pitch, availability_status, target_company_stages, linkedin_url, profile_image_url` |
| `experiences_public` | `id, candidate_id, company_name, title, title_progression, start_date, end_date, is_current, bullet_points, display_order` |
| `skills_public` | `id, candidate_id, skill_name, category, self_rating, years_experience` |
| `gaps_weaknesses_public` | `id, candidate_id, gap_type, description, interest_in_learning` |
| `recommendations_public` | `id, candidate_id, recommender_name, recommender_title, recommender_company, recommendation_text` (= `COALESCE(CASE WHEN translation_reviewed THEN recommendation_text_en END, recommendation_text)`), `original_text`, `is_translated` (= true only when the served text is a **reviewed** translation), `display_order` — only `is_public = true` rows |
| `site_content_public` | `key, group_name, value` — only `publish_status = 'published'` |
| `content_collections_public` | `key, base, sort_order, hub, updated_at` — only `publish_status = 'published'` |
| `content_docs_public` | `id, collection_key, slug, sort_order, doc, updated_at` — only when doc AND parent collection are `published` |
| `site_sections_public` | `id, section_key, label, description, display_order` — only `is_visible = true` rows |
| `fun_links_public` | `id, href, title, description, tag, icon, display_order` — only `is_active = true` rows |
| `holiday_banners_public` | `id, banner_key, emoji, message, gradient_from, gradient_via, gradient_to, particles, dismiss_animation, start_date, end_date, display_order` — only `is_active = true` rows inside their `start_date`/`end_date` window |
| `cv_settings_public` | `headline_title, subtitle, summary, achievements, skills_keywords, certifications, education, details, earlier_note, interactive_note, banner_note, footer_note, site_url` (the singleton row) — **never `creation_prompt`**, which is operator-only prompt text |

---

## 4. Read RPCs (called by the site with the anon/publishable key)

All are `security invoker`, `set search_path = ''`, `GRANT EXECUTE` to
`anon, authenticated`, revoked from `public`. Because they are invoker RPCs,
everything they read must be readable by the caller — which is why the public
registries and the CV singleton are read through their `*_public` views, not
the base tables (no API role holds a base-table grant).

| Function | Returns | Purpose |
|---|---|---|
| `get_public_homepage_data()` | jsonb | One-call homepage payload: `profile`, `experiences` (ordered `start_date desc nulls last`), `skills`, `gaps`, `recommendations`, `siteSections` (visible only), `funLinks` (active only), `holidayBanner` (single active banner in window, ordered by `display_order`) — reads the registries through `site_sections_public` / `fun_links_public` / `holiday_banners_public`, never the base tables |
| `get_public_homepage_route()` | jsonb | `homepage` + `contentCatalog` (collections with doc slugs/labels) — used by SSR home |
| `get_public_content_catalog(p_include_descriptions boolean default true)` | jsonb | Full catalog: `key`, `base`, `hub {h1, description}`, `docs [{slug, h1, description?, label}]` — powers nav, sitemap, related-picker |
| `get_public_content_route(p_collection_key text, p_slug text default null)` | jsonb | Hub or doc payload + `relatedLinks` — direct refs, then backlinks, then tag matches, max 6, deduped; null for missing collection |
| `get_public_sitemap_data()` | jsonb | `key`, `base`, `sort_order`, `docs [{slug, updated_at}]` for `sitemap.xml` |

---

## 5. Private schema (`private`)

Schema `private`: `REVOKE ALL ON SCHEMA private FROM public`; `USAGE` granted
to `authenticated`, `anon`, `service_role` (as needed by the view wrappers /
edge functions).

`private.api_*` views (`security_barrier = true`), one per public surface,
hold the actual read logic (published/active filters, `COALESCE` for
translations). The `public.*_public` wrappers just re-select from them.
List: `api_candidate_profile_public`, `api_experiences_public`,
`api_skills_public`, `api_gaps_weaknesses_public`,
`api_recommendations_public`, `api_site_content_public`,
`api_content_collections_public`, `api_content_docs_public`,
`api_site_sections_public`, `api_fun_links_public`,
`api_holiday_banners_public`, `api_cv_settings_public`.
`SELECT` granted to `anon`, `authenticated`, `service_role`; revoked from
`public`.

**Every change to a `private.api_*` view is an authorization change.** The view
executes outside the caller's base-table privileges, so its row filters and projected columns
are part of the effective authorization boundary: keep the projected columns and required
predicates as an explicit allowlist beside the view (`supabase/views/api_*.columns.json` or an
inline table in the migration), compare the definition against that allowlist with a schema test
(`pg_get_viewdef('private.api_<table>', true)`), one negative test for every private field
(`SELECT <column> FROM private.api_<table>` as `anon` must fail), and an approval for any
expansion of a public view — the release evidence carries a migration review showing no
unapproved view expansion (`references/secure.md` §4.1).

Monitoring RPCs live in `private` as SECURITY DEFINER bodies:
`private.get_monitoring_stats()`, `private.get_cache_sizes()`,
`private.get_database_size()` (admin-guarded with `is_admin()`), with thin
`public` `security invoker` wrappers. In the hardened reference the public
wrappers are **revoked from anon/authenticated** — service-role/operator use
only (the site never calls them; keep them out of the client bundle).

---

## 6. ContentDoc JSONB shape (`content_docs.doc`)

```jsonc
{
  "h1": "Document title",          // rendered <h1>, required
  "label": "Short nav label",      // fallback: h1
  "description": "SEO/related-link blurb",
  "intro": "Lead paragraph",
  "tags": ["tag-a", "tag-b"],      // used for related-link tag matching
  "related": ["collection/slug", "other/collection/slug"], // direct refs
  "faqs": [{ "q": "...", "a": "..." }],
  "blocks": [
    { "type": "p", "text": "..." },
    { "type": "h2", "text": "..." },
    { "type": "h3", "text": "..." },
    { "type": "list", "ordered": false, "items": ["...", "..."] },
    { "type": "steps", "items": [{ "title": "Step title", "text": "Step text" }] },
    { "type": "table", "caption": "...", "headers": ["..."], "rows": [["..."]] },
    { "type": "checklist", "title": "...", "items": ["...", "..."] },
    { "type": "callout", "title": "...", "text": "..." },
    { "type": "diagram", "diagram": "<diagram-key>", "caption": "..." },
    { "type": "rich", "html": "<p>sanitized allow-list HTML</p>" }
  ]
}
```

`rich` HTML is sanitized server-side (`sanitizer` crate allow-list: `img` with an
**https** source only — no `http:`, no `data:` URIs, no SVG — restricted to the
hosts in the CSP `img-src` allowlist; self-hosted `kb-images` objects are the
default, third-party origins are the exception) at read time. An approved external image is
downloaded, validated and stored in `kb-images` before it is referenced; the site serves images
from controlled storage, so an approved third-party host is an exception that is mirrored, not
hot-linked. The admin editor produces
`blocks`; the SI generation functions produce the same shape.

---

## 7. Functions, triggers, hooks, cron

### SECURITY DEFINER helpers (service_role only unless noted)

| Function | Signature | Notes |
|---|---|---|
| `check_rate_limit` | `(p_ip_address text, p_function_name text, p_max_calls integer, p_window_minutes integer) → boolean` | Aligned window (`date_trunc` on `p_window_minutes`); deletes entries older than 1h through `idx_rate_limits_window_start`; inserts/increments; false = blocked. `GRANT EXECUTE` to `service_role` only |
| `get_chat_cache` | `(p_hash text, p_question text) → text` | 48h TTL; exact hash → `normalized_question` (index probe) → hybrid fuzzy (bigram Dice ≥ 0.52 with ≥ 2 overlapping tokens, or ≥ 0.68; long texts >200 chars need ≥ 0.75; length-ratio guard 0.4). The fuzzy step reads at most the most recent **200** rows inside the TTL window — a bounded candidate set, so a miss cannot cost the size of the cache. Raising the bound trades latency for hit rate; measure before changing it |
| `set_chat_cache` | `(p_hash text, p_question text, p_response text) → void` | upsert on `question_hash`, writing `normalized_question` alongside; deletes > 48h through `chat_response_cache_created_at_idx` |
| `get_jd_cache` | `(p_hash text) → jsonb` | 7-day TTL |
| `set_jd_cache` | `(p_hash text, p_jd text, p_result jsonb) → void` | upsert on `jd_hash`; deletes > 7 days through `jd_analysis_cache_created_at_idx` |
| `insert_rag_metric` | `(p_function_name text, p_cache_hit boolean, p_topics_activated text[], p_prompt_chars integer, p_input_tokens integer default null, p_output_tokens integer default null, p_question_preview text default null) → void` | scrubs PII from the preview (emails, phone/ID-like digit runs, URLs and query strings), truncates to 100 chars, stores `NULL` when nothing survives; deletes rows > **7 days** through `rag_metrics_created_at_idx` |
| `is_admin` | `() → boolean` | **`STABLE`** — the JWT claim and the allowlist row are fixed for the statement, the invariant the policy rule rests on; the once-per-statement evaluation itself comes from writing the call as `(select is_admin())` (§10) |
| `normalize_cache_question` | `(p_text text) → text` | IMMUTABLE; lowercase, strip punctuation, light plural stemming, stop-word removal — for cache hit quality |
| `bigram_similarity` | `(a text, b text) → float` | IMMUTABLE; Dice coefficient on normalized bigrams |
| `set_updated_at` | trigger | sets `NEW.updated_at = now()` |

### Public read RPCs — see §4

### Auth hook

| Function | Purpose |
|---|---|
| `check_email_domain()` | trigger function: `BEFORE INSERT ON auth.users` — rejects emails not ending `@<your-domain>` (reference `@<your-domain>`). `GRANT EXECUTE` to `supabase_auth_admin`. Enforces the domain even if the dashboard hook is not wired |
| `hook_restrict_signup_by_email_domain(event jsonb) → jsonb` | Supabase auth hook: returns `{decision: 'continue'}` or `{decision: 'reject', message}`. `GRANT EXECUTE` to `supabase_auth_admin`; revoked from `public`/`anon`/`authenticated`. **Wire it in the dashboard after deploying the functions:** Authentication → Hooks → Customize Signup → select the function — this gives users the friendly rejection message |

### Triggers

`set_updated_at` before update on: `content_collections`, `content_docs`,
`site_content`, `site_sections`, `fun_links`, `holiday_banners`, `cv_settings`.

`purge_cv_documents` after update or delete on `cv_settings`
(`FOR EACH STATEMENT`): `DELETE FROM public.cv_documents`. A settings edit
changes the CV, so every cached PDF is stale the moment it lands — the same
statement that invalidates `source_hash` clears the cache rather than leaving
orphan rows behind.

`purge_si_caches` after insert, update or delete on `values_culture`,
`faq_responses` or `si_instructions` (`FOR EACH STATEMENT`):
`DELETE FROM public.chat_response_cache`. Those three tables are the private SI
context, and `cache_version` includes their hash — purging makes the invalidation
immediate rather than depending on every caller recomputing the version.

`audit_admin_change` after insert, update or delete on each administrator-editable
table (`FOR EACH ROW`, SECURITY DEFINER): appends one `public.admin_audit` row —
actor, operation, table, row id, request id, before/after hashes — for the tables
listed in §2.3. It is the only writer of that table, and it raises if a caller
tries to modify or delete an existing audit row.

### pg_cron

- `cleanup-rate-limits` — hourly `DELETE FROM public.rate_limits WHERE
  window_start < now() - interval '1 hour'` (safety net; the function already
  cleans on each call).
- `cleanup-rag-metrics` — daily `DELETE FROM public.rag_metrics WHERE
  created_at < now() - interval '7 days'` (mirrors the in-function TTL; the
  SI endpoints are quiet weeks, so the insert-time sweep alone is not a
  guarantee).
- `cleanup-cv-documents` — daily `DELETE FROM public.cv_documents WHERE
  generated_at < now() - interval '30 days'` (regenerable cache hygiene; the
  `cv_settings` trigger handles correctness, this handles size).
- `cleanup-admin-audit` — daily `DELETE FROM public.admin_audit WHERE at <
  now() - interval '400 days'`, **after** the off-platform export of
  `references/operate.md` §4.1 confirms the batch is stored: the trail is pruned
  only from a copy that exists elsewhere.

Requires the `pg_cron` extension (schema `pg_catalog`).

---

## 8. Storage: bucket `kb-images`

| Setting | Value |
|---|---|
| `id` / `name` | `kb-images` |
| `public` | `true` (objects render from public URLs) |
| `file_size_limit` | `5242880` (5 MB) |
| `allowed_mime_types` | `['image/png','image/jpeg','image/webp','image/gif']` — **no SVG** (scriptable content; removed in hardening) |

Policies on `storage.objects`:

| Policy | Target | Rule |
|---|---|---|
| `kb-images admin select` | `FOR SELECT TO authenticated` | `bucket_id = 'kb-images' AND (select is_admin())` (admin image picker listing; a public bucket needs no public SELECT policy — object URLs work directly) |
| `kb-images admin insert` | `FOR INSERT TO authenticated` | `bucket_id = 'kb-images' AND (select is_admin())` |
| `kb-images admin update` | `FOR UPDATE TO authenticated` | `bucket_id = 'kb-images' AND (select is_admin())` |
| `kb-images admin delete` | `FOR DELETE TO authenticated` | `bucket_id = 'kb-images' AND (select is_admin())` |

Uploads are named server-side (a generated UUID plus a format-derived
extension, never the client filename); the sanitizer allow-list (`<img>` **https
only**, no `data:` URIs, hosts limited to the CSP `img-src` allowlist) applies at
render time, and objects are served from a dedicated cookieless origin under
`Referrer-Policy: no-referrer` so an external page cannot learn a visitor's
requests and an object request carries no cookie.

**The ingest pipeline is stricter than the bucket.** MIME allow-lists and the size
cap are the outer bound; the upload path also (1) verifies the **detected** format
against the claimed one — magic bytes, not the `Content-Type` header — and rejects
a mismatch; (2) **decodes and re-encodes** the image server-side so a malformed
decoder payload or a polyglot never reaches storage as-is; (3) strips all metadata
(EXIF, colour profiles, comments); (4) enforces pixel and decompression limits
before decoding, so a small file cannot expand into a memory bomb; and (5) scans
or quarantines anything that fails (1)–(4) instead of storing it. The bucket is
**public by design**: every object URL is fetchable by anyone who has it, so
`kb-images` holds publishable material only. The admin image library says so in
plain words, non-public material belongs in a private bucket served by signed
URLs, and a takedown path exists — delete the object, purge the CDN/browser cache
entry, and record the removal (`references/operate.md` §4.3).

The upload flow classifies before it stores: only publishable material is accepted, and the object
URL answers with `X-Robots-Tag: noindex` so a known URL is not crawled. Every upload, replacement
and deletion is recorded with actor, object, timestamp and request id — storage-object changes are
outside `audit_admin_change` (`DATABASE_SCHEMA.md` §2.3), so the recording step belongs in the
upload path.

---

## 9. Edge functions and the service-role access matrix

All edge functions deploy with `--no-verify-jwt` (auth by the ingress shared secret / Turnstile /
admin check / origin gate) and enforce CORS allowlists (prod domains + staging
only) plus 405/415 guards (`_shared/http.ts`). **The function URL is not a public entry point:**
the Worker proxies public SI/CV requests to the functions and carries a shared secret (or a signed,
short-lived assertion) that the function verifies before any handling; the client address is taken
only from the header the Worker sets; a request without the secret is rejected before rate-limit
evaluation. `--no-verify-jwt` switches off the platform's JWT check only — it does not make the
function an unauthenticated surface. SI calls go through a shared client —
the reference client is `_shared/deepseek.ts` and the reference provider is
DeepSeek, the default but not a requirement (the owner may choose another
provider). The API key is read from the
**`deepseek`** edge-function secret (`Deno.env.get("deepseek")`), never
shipped to the browser. Set it with `supabase secrets set deepseek=<sk-...>`.

| Function | Purpose | DB access (service role) |
|---|---|---|
| `chat` | "Ask about my work" — RAG over the knowledge base, topic detection, DeepSeek, response cache, per-IP rate limit | `content_docs_public` read; `check_rate_limit`, `get/set_chat_cache`, `insert_rag_metric` |
| `analyze-jd` | Paste a job description → honest fit analysis; JD cache; per-IP rate limit | `candidate_profile_public`, `experiences_public`, `skills_public`, `gaps_weaknesses_public`, `recommendations_public` reads; `check_rate_limit`, `get/set_jd_cache`, `insert_rag_metric` |
| `generate-cv` | CV/PDF generation. The Turnstile response arrives **only in a `POST` body** (never a URL) and is verified server-side; a verified `POST` mints a short-lived single-use **signed download token**, and the `GET`/`HEAD` that fetch the PDF must present it — so no method is unverified and no challenge reaches a log, a referrer or browser history. Reads the full `cv_settings` row (including `creation_prompt`) with the **service-role** client; PDF cached in `cv_documents` keyed by the hash of the whole CV input | `cv_settings` read (**service role**), `cv_documents` write (service role), `check_rate_limit`, `insert_rag_metric` |
| `generate-doc-content` | Admin: DeepSeek generates draft doc content (blocks) for the KB editor | reads/writes via authenticated admin JWT |
| `generate-doc-tags` | Admin: DeepSeek suggests tags for a doc | admin JWT |
| `generate-faq-labels` | Admin: DeepSeek suggests FAQ labels | admin JWT |
| `translate-recommendation` | Admin: DeepSeek translates a recommendation to English → writes `recommendations.recommendation_text_en` and forces `translation_reviewed = false`; the view serves the translation only after an admin confirms it (`is_translated` then true) | authenticated admin JWT |
| `contact` | Contact form: `POST /functions/v1/contact` from the site's own origin — verifies Turnstile server-side, caps and validates every field, rate-limits per IP, rejects disposable/undeliverable sender domains, inserts into `contact_messages` and sends one mail to the owner through the Email Sending binding (`references/contact-form.md`) | `contact_messages` insert (service role); no public read |
| `get-contact` | Public contact endpoint: `GET /functions/v1/get-contact` → `candidate_profile_public` fields (`name, title, elevator_pitch, availability_status, linkedin_url, target_company_stages`); 404 when no profile row; contact info never includes email/phone | `candidate_profile_public` read |
| `sitemap` | Dynamic `sitemap.xml` from the catalog (published docs only) — crawlers see publish/unpublish without redeploy | `get_public_sitemap_data()` |
| `abuse-alert` | Scheduled watchdog (every 15 min via `supabase/config.toml` `schedule = "*/15 * * * *"`): aggregates `rag_metrics` over the window, compares against env thresholds (`ABUSE_WINDOW_MINUTES`, `ABUSE_MAX_CALLS_CHAT/JD/CV`, `ABUSE_MAX_TOKENS`), writes breaches to `abuse_alerts`; `detail` is built from aggregates only — counts, thresholds, window sizes, timestamps, function names, never question text, user content, IPs or PII; optional counts-only webhook mirror (`ABUSE_ALERT_WEBHOOK_URL` — counts only, same rule). The 15-minute run is the aggregate watchdog, not the whole cost control: the SI endpoints enforce a global token/cost budget, a per-endpoint concurrency cap and a maximum output size ahead of the provider, the prepaid provider balance is the hard stop (ADR-0014 — the provider documents no console-level cap), and a budget or breaker trip alerts immediately rather than waiting for this window | `rag_metrics` read, `abuse_alerts` write |

**Admin-function authentication (non-negotiable):** because the four admin
functions deploy `--no-verify-jwt`, they must verify the caller's JWT
**themselves** — check presence AND signature via the Supabase client
(`auth.getUser()` against the service-role client — decoding the JWT without
verifying the signature is NOT authentication). Behaviour contract:

- no `Authorization: Bearer` header → `401`;
- tampered/forged token → `401`;
- valid token of a NON-admin user → `403`;
- valid admin token → works.

The Phase 8 audit and the Step 11 gates test these four cases plus the two ordering cases below.

**Ordering is part of the contract.** The `OPTIONS` CORS preflight — which
carries no credentials by design — is the **only** response a function may
return before the auth check. Every other request, on every method and path,
runs the signature-verifying `auth.getUser()` first: before the method guard,
before the body guard, before any handler logic. A path that can return before
auth (an early `GET` branch beside a `POST`-only guard is the classic shape) is
an auth bypass even though the token is verified somewhere else in the file.

So the audit adds two cases to the four above: `OPTIONS` returns the preflight
response **without** a token, and a tokenless non-`OPTIONS` request returns
`401` **even for an unsupported method** — proving no handler path is
reachable ahead of the auth check. This half of the contract is a **code-review gate**: the §12
audit covers the data boundary and cannot see a function's control flow, so the ordering rule is
proven by reading each function's source (the first statement after the preflight is the
signature-verifying `auth.getUser()`; the preflight is entered only for `OPTIONS`) alongside the two
probes above — `references/secure.md` §3 item 6.

**The same ordering rule covers every service-role endpoint, not only these four.** For the
non-admin service-role endpoints — `chat`, `analyze-jd`, `generate-cv`, `get-contact`, `sitemap`,
`abuse-alert` — the check that must precede method parsing, body parsing, business logic and
database access is their real control: the origin/rate-limit check, the Turnstile `siteverify` on
`generate-cv`, and the scheduler for `abuse-alert`. Their case matrix is adapted accordingly — no
credential, forged credential, expired/replayed credential, degraded rate-limit key, unsupported
method, malformed body, plus the two ordering cases above — and it is recorded per release
(`references/secure.md` §3, §5).

**Who uses the service role, and who must not.** The matrix above names the client each function
uses: the four admin functions read and write with the caller's admin JWT, and the service-role
client is confined to the functions that genuinely need the RLS bypass (`chat`, `analyze-jd`,
`generate-cv`, `get-contact`, `sitemap`, `abuse-alert`). Where a handler does not need to bypass
RLS it reads and writes with the caller's JWT or an invoker RPC — never a general service-role
client on a user-controlled path. Each function reaches the database only through the grants the
migration gives it — the per-function access matrix above is enforced by those grants, and every
function carries a negative test proving an out-of-scope table fails (`references/secure.md` §7).
The service-role key is held only by the functions that require it, and no other secret is readable
from those functions; the `SUPABASE_SERVICE_ROLE_KEY` rotation
is rehearsed — rotated on the schedule in `references/operate.md` §6, with the affected functions
re-deployed and the live smoke re-run — before launch and at each release, and the rotation record
is release evidence (`references/assurance.md` §2).

Explicit service-role grants the migrations add (idempotent, additive):

- `USAGE ON SCHEMA private`; `SELECT` on all `private.api_*` views.
- `SELECT` on all `public.*_public` views.
- `EXECUTE` on `check_rate_limit`, `get/set_chat_cache`, `get/set_jd_cache`,
  `insert_rag_metric`, `is_admin`.
- `ALL` on `abuse_alerts`.

**Rate-limit key — one trusted header.** `check_rate_limit` is keyed on the
client IP the **platform** sets (`cf-connecting-ip` on the reference runtime),
and on nothing else. `x-forwarded-for` is client-appendable and must never be
read, preferred, or used as a fallback; if the platform header is absent the
function fails closed (structured error + alert) instead of keying the limit on
attacker-controlled input. Confirm at setup that the platform sets and strips
that header — that is the IP-header trust test (`references/secure.md` §5), a
mandatory gate, not a smoke test.

Edge functions with `verify_jwt = false` must not be reachable without a
credential or origin check: the ingress shared secret + CORS allowlist + Turnstile (CV) + per-IP rate
limits (SI) + admin JWT checks cover this. Remember: CORS is browser-only —
the function URLs stay internet-reachable and a direct call without the ingress secret is answered
`401`/`403`; the rate limits / Turnstile / JWT checks are the actual access control.

---

## 10. RLS and grants — summary matrix

**Threat model — read once.** The RLS model below is the actual security
boundary of the site. The other controls in the kit (rate limits, input
caps, response caching, Turnstile) limit **abuse and excessive SI use** —
they are not designed to stop a determined attacker. Never treat them as
attack protection; verify the RLS model instead (see §12).

Base tables: RLS **enabled everywhere**. Pattern per table family:

| Family | Tables | anon | authenticated | service_role |
|---|---|---|---|---|
| Profile (private context) | `values_culture`, `faq_responses`, `si_instructions` | denied (deny policy, no grants) | `SELECT`/writes only via `is_admin()` policies | bypasses RLS |
| Profile (public surface) | `candidate_profile`, `experiences`, `skills`, `gaps_weaknesses`, `recommendations` | deny policy on base table (**no anon base-table access**), reads via `*_public` views | `is_admin()`-gated CRUD | bypasses RLS |
| Content | `content_collections`, `content_docs`, `site_content` | denied directly; reads via `*_public` views | `is_admin()`-gated CRUD | bypasses RLS |
| Site chrome | `site_sections`, `fun_links`, `holiday_banners` | denied directly (deny policy, no grants); reads via `site_sections_public` / `fun_links_public` / `holiday_banners_public` — the visible/active/window filters live in the private `api_*` view | `is_admin()`-gated CRUD | bypasses RLS |
| CV | `cv_settings`, `cv_documents` | `cv_settings`: denied directly; the public CV content reads through `cv_settings_public` (never `creation_prompt`); `cv_documents`: denied (deny-all) | `cv_settings`: `is_admin()` reads and writes; `cv_documents`: denied | bypasses RLS |
| Ops | `rate_limits`, `chat_response_cache`, `jd_analysis_cache`, `rag_metrics`, `abuse_alerts`, `admin_audit` | denied (deny-all policies; `abuse_alerts` additionally has explicit REVOKEs; `admin_audit` has no policy for any API role) | `abuse_alerts`: admin `SELECT`/`UPDATE`; `admin_audit`: read only through the `is_admin()`-guarded RPC, no write grant | bypasses RLS |

**Privileged writes need a completed second factor.** Privileged write policies on the admin tables
and the admin-guarded `private.get_*` monitoring RPCs carry a restrictive
`(select auth.jwt()->>'aal') = 'aal2'` check, so a session that has not completed the second
factor cannot write (`references/secure.md` §2 item 13).

Grant hygiene (from the hardening migrations, keep them):

- Revoke `INSERT/UPDATE/DELETE/TRUNCATE/REFERENCES/TRIGGER` on all
  `public.*_public` views from `anon, authenticated, public` — the view layer
  is read-only.
- Revoke write grants on deny-all tables and on admin tables from `anon`.
- Keep `authenticated` write grants on admin tables — the RLS model depends
  on them (Postgres enforces grants AND policies; the admin JWT write path
  needs both).
- `anon` holds `SELECT` on **no base table**: the public registries and
  `cv_settings` read through their `*_public` views, so their base-table
  grants and the old `USING (true)` read policy are gone. Base-table read
  policies on those tables are `is_admin()`-only, like the profile and content
  families. Before revoking anything that looks "dead", grep
  `supabase/functions/**` for the table — an edge function using the
  publishable key is a legitimate reader (this exact mistake broke
  `generate-cv` once — `references/pitfalls.md` D2 has the write-up). Companion rule: a function that needs a column the public
  view hides (`creation_prompt`) uses the **service-role** client, never a
  wider public grant.
- `EXECUTE` on cache/utility RPCs: `service_role` only. `is_admin()`:
  `authenticated` (RLS uses it via SECURITY DEFINER regardless).
- The admin path is two conditions, not one: `is_admin()` **and** the caller's
  `auth.uid()` present in `private.admin_allowlist` (§1). A `role` claim alone does
  not open the admin tables, and the allowlist changes only by a reviewed migration.

**Policy cost is part of the schema, not tuning.** A policy runs per row, so two habits are
required rather than preferred:

- A helper whose value is fixed for the statement — `is_admin()`, `auth.uid()`,
  `auth.jwt() ->> 'aal'` — is written `(select is_admin())` in the policy. Postgres then plans it as
  an InitPlan evaluated **once** for the scan; called bare it is re-evaluated for every row the
  policy touches, and the cost grows with the table, exactly where RLS is supposed to be cheap.
  `is_admin()` is `STABLE` for the same reason (§7), and the `aal` check above already uses this
  form.
- Every column a policy or a view filters on has an index to filter with — the
  `publish_status` / `is_active` / `is_visible` / `is_public` partial indexes in §2 exist for this.
  An unindexed predicate on a growing table makes each public read a sequential scan that also runs
  the policy on every rejected row.

---

## 11. Applying and verifying

1. Commit migrations under `supabase/migrations/` with timestamped names
   (`YYYYMMDDHHMMSS_description.sql`).
2. `supabase db push` (or Management API / dashboard SQL editor) — aligns
   local with remote. Keep the **migration inventory** — `supabase migration list` against the
   linked project — with the release: the schema history is complete and no migration is pending,
   and a pending migration blocks the release.
3. Gate:
   - **RLS enumeration (§12)** — every table RLS-enabled, anon write denied
     on EVERY base table (raw client test per table, not just one), anon
     base-table `SELECT` denied on EVERY base table — the public registries
     and `cv_settings` included; their public reads go through the views;
   - anon can `SELECT` every `public.*_public` view (registry and CV views
     included) and call every `get_public_*` RPC;
   - admin JWT can write (admin panel CRUD works);
   - `kb-images`: anon URL fetch 200, anon listing `[]`, admin upload works;
   - signup is disabled (`[auth] enable_signup = false`); a foreign-domain attempt is refused as defence in depth;
   - `check_rate_limit` returns true then false past the cap.
4. Apply migrations **before** deploying schema-dependent Worker changes —
   deploy workflows never run migrations.

5. **Every object added by this reference is reversible, and the down step
   travels with it.** The added indexes drop with `DROP INDEX <name>`. The new
   `normalized_question` column is added in three steps and unwound in reverse:
   add it nullable, backfill `normalize_cache_question(question)`, then
   `SET NOT NULL` — the backfill is the one write this migration performs, and it
   touches a cache. Its down step is `ALTER TABLE public.chat_response_cache
   DROP COLUMN normalized_question` **together with the previous bodies of
   `get_chat_cache` and `set_chat_cache`**: those functions read and write the
   column, so dropping it without restoring them breaks every cache write. The
   storage-policy and `is_admin()` changes revert to the previous `CREATE POLICY`
   / `CREATE OR REPLACE FUNCTION` text, carried in the same migration. Nothing
   else is irreversible: no column is narrowed, no table is dropped, and no
   existing row outside that cache column is rewritten. A migration that cannot
   offer a down step says so in the migration file.

---

## 12. Final RLS audit (run before launch and after EVERY schema change)

The RLS model is the security boundary — audit it with SQL, never by
eyeballing. Run these queries in the Supabase SQL Editor and check every row
against the matrix in §10.

**A. Every base table must have RLS enabled:**

```sql
select c.relname as table_name, c.relrowsecurity as rls_enabled
from pg_class c
join pg_namespace n on n.oid = c.relnamespace
where n.nspname = 'public'
  and c.relkind = 'r'
order by c.relname;
```

Every row must show `rls_enabled = true` (there are 23 tables in this
schema). Any `false` is a launch blocker.

**B. anon/authenticated grants on BASE tables (must match §10):**

```sql
select grantee, table_name, privilege_type
from information_schema.role_table_grants
where table_schema = 'public'
  and grantee in ('anon', 'authenticated')
  and table_name not like '%\_public'   -- base tables only; views are C
order by table_name, grantee, privilege_type;
```

Expected: `authenticated` has CRUD on admin tables; `anon` has **no row at
all** — its reads are `SELECT` on `*_public` views, which the filter above
excludes, so any base-table grant to `anon` is a launch blocker. Any anon
`INSERT/UPDATE/DELETE`, and any grant on the deny-all tables
(`rate_limits`, `chat_response_cache`, `jd_analysis_cache`, `rag_metrics`,
`cv_documents`), is a launch blocker too.

**C. View layer is read-only (for the API roles):**

```sql
select grantee, table_name, privilege_type
from information_schema.role_table_grants
where table_schema = 'public'
  and table_name like '%\_public'
  and lower(grantee) in ('anon', 'authenticated', 'public')
  and privilege_type <> 'SELECT'
order by table_name, grantee;
```

Must return **zero rows**. Note: the **owner** (`postgres`) and
`service_role` legitimately hold write grants on views — the owner always
retains ALL privileges and the service role has Supabase's default `ALL`.
They are NOT part of this check; only anon/authenticated/public write grants
on the view layer are launch blockers (they would let a client write
through an auto-updatable view).

> **Catalog trap in C:** `information_schema.role_table_grants.grantee` is
> text-like and the `anon`/`authenticated` role names are lowercase in
> Postgres, but `PUBLIC` appears in that view as the uppercase literal
> `'PUBLIC'`. A filter listing lowercase `'public'` therefore matches
> nothing, which is why the comparison above is `lower(grantee)`.

**D. Write-RPC EXECUTE grants — only the owner and service_role may have
them (no anon/authenticated/public):**

```sql
select p.proname,
       case when g.grantee = 0 then 'public' else pg_get_userbyid(g.grantee) end as grantee
from pg_proc p
join pg_namespace n on n.oid = p.pronamespace
cross join lateral aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) g
where n.nspname = 'public'
  and p.proname in ('check_rate_limit','get_chat_cache','set_chat_cache',
                    'get_jd_cache','set_jd_cache','insert_rag_metric')
  and (g.grantee = 0 or pg_get_userbyid(g.grantee) in ('anon', 'authenticated'))
order by p.proname;
```

Must return **zero rows**. The owner implicitly holds EXECUTE and
`service_role` is granted explicitly — neither is a finding; any
anon/authenticated/public EXECUTE on the cache/rate-limit RPCs is a launch
blocker.

> **Catalog traps in D:** `aclexplode()` exposes `grantee` as `oid`, not
> text, so comparing it directly to `'anon'` raises
> `invalid input syntax for type oid` and the query never returns. `PUBLIC`
> is oid **0**, and `pg_get_userbyid(0)` returns `unknown (OID=0)`, **not**
> `'public'`, so a filter spelled `pg_get_userbyid(g.grantee) = 'public'`
> silently misses every `PUBLIC` grant. That matters here because a function
> whose ACL was never revoked from `PUBLIC` shows up only through
> `coalesce(p.proacl, acldefault('f', p.proowner))`; the `g.grantee = 0` arm
> is what catches it. The `case` in the select list prints `'public'`
> instead of a bare oid.

**E. Deny-all policies still deny (show the actual qualifiers):**

```sql
select tablename, policyname, cmd, permissive, roles, qual, with_check
from pg_policies
where schemaname = 'public'
  and tablename in ('rate_limits','chat_response_cache','jd_analysis_cache',
                    'rag_metrics','cv_documents')
order by tablename, policyname;
```

Each table must have a deny-all policy (`cmd = 'ALL'`, `qual` = `false`,
`roles` covering all roles). Inspect the `qual`/`roles` columns — do not
assume from the policy name alone.

**F. Policy inventory — every policy on every base table, human-checked
against §10:** the checks above cover grants; policies are what actually
gate rows. Run this and verify each row matches the matrix (admin tables
must have NO permissive policy allowing non-admin `authenticated` access —
look for `is_admin()` in the qual of every admin-table policy):

```sql
select tablename, policyname, cmd, permissive, roles, qual, with_check
from pg_policies
where schemaname = 'public'
  and tablename in ('candidate_profile','experiences','skills',
                    'gaps_weaknesses','values_culture','faq_responses',
                    'si_instructions','recommendations','content_collections',
                    'content_docs','site_content','site_sections','fun_links',
                    'holiday_banners','cv_settings','abuse_alerts')
order by tablename, policyname;
```

Specific things to verify by eye: `values_culture`/`faq_responses`/
`si_instructions` have NO policy allowing `anon` or unrestricted
`authenticated` reads; `candidate_profile`/`experiences`/`skills`/
`gaps_weaknesses`/`recommendations`/content tables have no `FOR SELECT TO
anon USING (true)`; the registry tables (`site_sections`, `fun_links`,
`holiday_banners`) and `cv_settings` carry **no** public read policy — their
base-table read policies are `is_admin()` only, and the visible/active/window
row filters plus the `creation_prompt` exclusion live in the `private.api_*`
views behind the public view wrappers.

**G. Behavioral probe (REST, three keys):**

1. **anon** (publishable key): for EVERY table in §10 attempt `INSERT`,
   `UPDATE`, `DELETE` and expect `401/403`. `SELECT` on base tables must
   **fail on every one of them**, registries and `cv_settings` included; the
   same key must succeed on every `*_public` view and every `get_public_*`
   RPC. A base-table `SELECT` that succeeds is a launch blocker.
2. **authenticated non-admin** (any non-admin user's JWT — create a throwaway
   account): reads on the private tables (`values_culture`,
   `faq_responses`, `si_instructions`) must FAIL; writes on admin tables
   must FAIL; reads on public views must SUCCEED. A permissive
   `is_admin()` typo or a missing `is_admin()` check is exactly what this
   probe catches — do not skip it.
3. **admin** (the admin user's JWT): reads on the admin tables and `abuse_alerts` must SUCCEED;
   `admin_audit` remains read-only (no write grant for any API role); `values_culture` /
   `faq_responses` / `si_instructions` reads must SUCCEED.

**H. The indexes and policy shape this reference depends on.** A missing index here is invisible
until the table grows, and the sweep it backs runs on the **write** path — so check it explicitly
rather than trusting the migration to have landed:

```sql
select tablename, indexname
from pg_indexes
where schemaname = 'public'
  and tablename in ('rate_limits','chat_response_cache','jd_analysis_cache',
                    'rag_metrics','cv_documents')
order by tablename, indexname;
```

These must be present: `idx_rate_limits_window_start`,
`chat_response_cache_created_at_idx`, `chat_response_cache_norm_idx`,
`jd_analysis_cache_created_at_idx`, `rag_metrics_created_at_idx`,
`cv_documents_generated_at_idx`. Each backs a sweep or a lookup described in §2.3/§7; a missing one
means that path reads the whole table.

```sql
select tablename, policyname, cmd, qual, with_check
from pg_policies
where schemaname in ('public','storage')
  and (
    (coalesce(qual,'')       ~* '\y(is_admin|auth\.uid|auth\.jwt)\(\)'
      and coalesce(qual,'')       !~* 'select\s+\(?\s*(is_admin|auth\.uid|auth\.jwt)\(\)')
    or
    (coalesce(with_check,'') ~* '\y(is_admin|auth\.uid|auth\.jwt)\(\)'
      and coalesce(with_check,'') !~* 'select\s+\(?\s*(is_admin|auth\.uid|auth\.jwt)\(\)')
  )
order by tablename, policyname;
```

Must return **zero rows**: a row means a policy calls a statement-stable helper bare, so it is
re-evaluated for every row the policy touches (§10). Three details are load-bearing, and each was
checked against a real catalogue before this query was written:

- **Case-insensitive (`~*`, `!~*`).** `pg_policies.qual` is `pg_get_expr` output and ruleutils
  deparses a wrapped call with an uppercase keyword — a compliant policy reads
  `( SELECT is_admin() AS is_admin)`. A case-sensitive exclusion matches nothing and the query
  reports **every** correctly written policy.
- **`qual` and `with_check` are tested separately.** They are independent: an `UPDATE` policy can
  carry the wrapped call in `USING` and a bare one in `WITH CHECK`, and a single predicate over
  their concatenation hides exactly that case.
- **`\(?` after `select`.** The deparsed form is not always `select f()`; the claim form comes back
  as `(( SELECT auth.jwt() … = 'aal2'))`, so the exclusion has to tolerate the parenthesis.

The companion check on the helper itself is `select proname, provolatile from pg_proc where proname
= 'is_admin'`, which must return `s` (`STABLE`): the rule above rests on the helper's value being
fixed for the statement, and a `VOLATILE` marking would contradict that invariant.

Automate B–H in a script (`scripts/audit-rls.mjs`) so the Phase 8 RLS audit
in the skill is one command; the script's expected output is the §10 matrix
with zero deviations.

Reference files in the source project: `supabase/migrations/*.sql`
(authoritative DDL), `supabase/config.toml` (edge-function schedules,
`verify_jwt = false`), `supabase/functions/_shared/deepseek.ts` +
`_shared/http.ts` (shared clients).

## 13. Contact inbox (`public.contact_messages`)

Added with the contact form (`references/contact-form.md`): one row per accepted visitor message.
The insert comes from the `contact` edge function with the service key; the browser never writes it.

```sql
create table public.contact_messages (
  id uuid primary key default gen_random_uuid(),
  name text not null check (char_length(name) between 1 and 120),
  email text not null check (char_length(email) <= 254),
  phone text check (char_length(phone) <= 40),
  subject text not null check (char_length(subject) between 1 and 100),
  message text not null check (char_length(message) between 1 and 5000),
  status text not null default 'new' check (status in ('new', 'read', 'deleted')),
  created_at timestamptz not null default now()
);

alter table public.contact_messages enable row level security;

create index contact_messages_created_at_idx on public.contact_messages (created_at desc);
create index contact_messages_status_idx on public.contact_messages (status);

-- Admin inbox only; no anon policy, no non-admin authenticated policy.
create policy "contact_messages admin read" on public.contact_messages
  for select to authenticated using (public.is_admin());
create policy "contact_messages admin update" on public.contact_messages
  for update to authenticated
  using (public.is_admin()) with check (public.is_admin());
create policy "contact_messages admin delete" on public.contact_messages
  for delete to authenticated using (public.is_admin());

-- Second factor (ADR-0009): an aal1 admin session cannot read the inbox either.
create policy "privileged access requires aal2" on public.contact_messages
  as restrictive for all to authenticated
  using (
    not public.is_admin()
    or not public.has_mfa_enrolled()
    or (select auth.jwt() ->> 'aal') = 'aal2'
  )
  with check (
    not public.is_admin()
    or not public.has_mfa_enrolled()
    or (select auth.jwt() ->> 'aal') = 'aal2'
  );

grant select, update, delete on public.contact_messages to authenticated;
grant all on public.contact_messages to service_role;
revoke all on public.contact_messages from anon;
```

The table joins the admin-gated set the final RLS audit (§12) enumerates, so it carries both the
`is_admin()` policies and the restrictive `aal2` policy. Retention: the scheduled sweep deletes rows
older than the period the site's privacy note states (default 12 months); `status = 'deleted'` rows
are removed first. The visitor's message is not a permanent archive.
