# references/design.md — from answers to the approved design contract

Load this at **Stage 2 (Design)**. Progressive loading applies: load only this file. Do **not**
load the schema, deploy or security references here (`AGENTS.md` §8) — the owner is choosing
colours and layout, not tables. **No section code is written before owner gate #1.**

Stage 2 turns the verbatim intake answers (`references/intake.md`) into an approved design
contract: a token set, a type scale, a spacing rhythm, a layout concept, responsive and
accessibility rules, and an ASCII wireframe. The design questions were asked once, in the Stage 1
conversation, in rounds over the design tree (`references/intake.md` §1 and §2); Stage 2 does not
re-ask them — it derives from the recorded answers. The owner approves tokens **and** sketch before
any section is built.

## 1. What Stage 2 produces

1. A token set defined as CSS custom properties in `styles/tokens.css`, plus the class contract (§2).
2. A type scale and a spacing rhythm (§3).
3. A layout concept: navigation, spotlight pattern, section rhythm, card style, footer (§4).
4. Responsive and accessibility rules (§5).
5. An ASCII wireframe of the home page top to bottom (§6).
6. The two scope decisions carried from intake: the focus/comprehensive answer (section budget) and
   the language mode (single, primary + metadata, or full UI) — both recorded in the contract.
7. **Owner gate #1:** the owner's explicit approval of tokens + sketch, recorded in
   `decisions.log` as a `design-contract` line (§7).

## 2. Design tokens and the class contract

Tokens live in `styles/tokens.css` as CSS custom properties on `:root`; the layered stylesheet
(`styles/public/main.css`, admin pages `styles/admin/main.css`) reads them with `var()`. The build
bundles and hashes the sheets; nothing is generated from a utility framework, so every class a
template uses is written by hand and listed in `styles/CLASSES.md`.

Layer order is the first statement of `main.css` and does not change:

```css
@layer reset, tokens, base, components, utilities;
```

Theme palettes (`:root`, `[data-theme="dark"]`, `[data-theme="contrast"]`) are **unlayered**, so no
component rule can outrank a theme switch.

| Token need | Custom-property namespace | Derived from |
|---|---|---|
| Colour ramps and roles | `--color-*` (`--color-canvas`, `--color-ink`, `--color-accent-500`, a semantic pair) | Q7 (colours), Q6 (vibe) |
| Font families | `--font-*` | Q8 (type mood) |
| Type scale (sizes) | `--text-*`, each with `--text-*-leading` | Q8, Q9 |
| Type details | `--weight-*`, `--tracking-*`, `--leading-*` | Q8 |
| Radius | `--radius-*` | Q6 (vibe), Q9 (density) |
| Shadow | `--shadow-*` | Q6, Q9 |
| Motion | `--ease-*`, `--duration-*` (plus `@keyframes`) | Q16 (effects), minus Q18 (hates) |
| Spacing base unit and steps | `--space-unit`, `--space-*` (multiples of the unit), `--section-gap`, `--inner-gap` | Q9 (density) |
| Measure and containers | `--measure`, `--container-*` | readability (§3) |
| Layering | `--z-*` | layout |

Breakpoints are **not** tokens: a custom property is not valid inside a media query, so the chosen
values are written literally in `@media` rules and documented in the header comment of
`tokens.css` (§5).

Example shape — every name and value below is **derived from the owner's answers and replaced by
the derived values**, never copied as a default:

```css
/* styles/tokens.css */
:root {
  /* colour roles: canvas / surface / ink / accent, plus one semantic pair */
  --color-canvas: oklch(0.98 0.005 90);
  --color-ink: oklch(0.22 0.01 260);
  --color-accent-500: oklch(0.62 0.17 250);

  /* fonts: at most two families, plus optional mono accent (self-hosted, subset woff2) */
  --font-display: "Newsreader", ui-serif, Georgia, serif;
  --font-body: "Inter", ui-sans-serif, system-ui, sans-serif;
  --font-mono: "JetBrains Mono", ui-monospace, monospace;

  /* type scale with paired line-heights */
  --text-2xl: 1.5rem;
  --text-2xl-leading: 2rem;

  /* radius, shadow, motion */
  --radius-card: 0.75rem;
  --shadow-card: 0 1px 2px oklch(0.22 0.01 260 / 0.08),
                 0 8px 24px oklch(0.22 0.01 260 / 0.06);
  --ease-out-soft: cubic-bezier(0.22, 1, 0.36, 1);
  --duration-reveal: 0.5s;

  /* spacing base unit and rhythm */
  --space-unit: 0.25rem;
  --section-gap: calc(var(--space-unit) * 24);
}

@keyframes reveal {
  from { opacity: 0; transform: translateY(0.5rem); }
  to   { opacity: 1; transform: none; }
}
```

**Class contract.** Authored names, one convention for the whole site:

- `block`, `block__element`, `block--modifier` (for example `card`, `card__title`, `card--featured`);
  utilities are few, named for their job (`visually-hidden`, `stack`), and live in the `utilities`
  layer.
- State is carried by attributes (`[aria-expanded]`, `[data-state="open"]`, `[hidden]`), not by
  toggled style classes. The only script-toggled classes are **hook classes** (`js` on `<html>`,
  the theme class or attribute, a reveal marker); each is listed in `styles/CLASSES.md` with who sets
  it and who reads it.
- `styles/CLASSES.md` lists every class, its layer and the template that owns it. A contract test
  in the `contracts` crate fails when a template uses a class with no rule or hook entry, and when a
  hook class is read by CSS but never set (or the reverse).
- Stored rich text renders inside one root (`.rich-text`) whose rules are unlayered, so component
  rules cannot restyle sanitized content.
- `font-size` of every `input`, `textarea` and `select` is at least `1rem`, set on the element
  selectors in the base layer (`references/pitfalls.md` A1).

Rules:

- Derive every value from an answer; if an answer is missing, ask rather than defaulting silently.
- A light/dark decision (Q9) becomes real: define both themes and name the default, or define one
  and say so.
- Hard constraints from Q18 (hated colours, fonts, animations, popups, carousels) are exclusions,
  not preferences. No token may reintroduce one.
- A hard constraint from Q18 covers copy as well as layout: a hated phrase, buzzword or writing
  style is an exclusion for the voice, and no section may reintroduce it.
- The **publication boundary** (Q29) carries the same force as Q18: nothing the owner listed as
  never-public appears in a section, an example, a token or the SI's context. Anything published
  about another person (Q28) is bounded by that person's consent, recorded before the entry is
  built.
- No secret, account or schema values belong in a token.

## 3. Type scale and spacing rhythm

**Type scale.** Choose one scale and name every step; do not improvise sizes per component.

- Body text at a comfortable reading size; headings step up by roughly 1.2–1.25.
- Encode each step as `--text-*` with a paired `--text-*-leading` so size and leading travel
  together; fluid steps use `clamp()` between a mobile and a desktop size.
- Build hierarchy with size, weight and space — not with extra font families. Two families maximum
  (display + body), plus at most one mono accent (Q8).
- Keep prose measure around 60–75 characters (`--measure`, applied as `max-inline-size`) for readability.

**Spacing rhythm.** Pick a base unit and use only multiples of it (`--space-*` are
`calc(var(--space-unit) * n)`).

- One section gap token controls the vertical rhythm between sections; one inner gap token controls
  card and component padding.
- Airy (Q9) means larger section gaps and more whitespace; dense means a tighter rhythm and more
  content per screen. Record which was chosen.
- Consistent rhythm is what makes separately built sections look like one page — apply the same
  tokens in every section.

## 4. Layout concept

Define all six parts before sketching:

- **Navigation** (Q12): top bar, sidebar, or minimal (logo + 2–3 links); sticky or not. On mobile
  it collapses to a working menu, still keyboard operable.
- **Main Character** (Q11): what holds the first 5 seconds. It must carry the one primary audience (Q2)
  and the one-line brand (Q1). Choose the pattern the owner named — portrait, headline + subline,
  terminal/typewriter intro, split layout, badge + CTA buttons, or an equivalent.
- **Section rhythm** (Q10, Q13): name every section and its order. Vary the layout between
  contained and full-bleed sections so the page has rhythm, and give each section one job. Typical
  sections available: navigation, Main Character (with the "Ask about my work" CTA), about, skills matrix,
  experience timeline, testimonials/recommendations, just-for-fun links, disclaimer, contact,
  footer — plus the SI surfaces (Q17). Build only the ones the owner chose; drop the rest.
- **Card style** (Q14): define one card primitive — padding, radius, border/shadow, hover — and use
  it for experience, skills, testimonials and collection entries. Variation is by content, not by
  inventing new card styles.
- **Data presentation** (Q14): experience as timeline or cards; skills as strong/moderate/gap
  columns, tag cloud, or progress bars; testimonials as quote cards, carousel, or grid.
- **Footer** (Q15): contact, links, disclaimer, CV button, knowledge-base navigation — whatever the
  owner listed, nothing they did not. Suggest one further entry, as a request rather than a
  requirement: the credit `Inspired by zabrowski.si`, linked to `https://zabrowski.si`. The owner
  may decline; never block the build, never re-ask after a refusal, never present it as a legal or
  licensing obligation. If accepted, it renders as an ordinary footer link, styled like the other
  footer links, accessible and not hidden from search engines. If declined, record the choice in
  `decisions.log` and drop it.

Also decide now where the SI chat lives (floating widget, dedicated section, or both) and whether
JD analysis is a dialog or a full page (Q17). These are section-level decisions, not build details.

- **Language mode** (Q23 follow-up): single, primary + secondary metadata, or full UI. It changes
  what the layout must hold (a language switch, translated routes, or nothing visible at all) and is
  not a Stage 5 afterthought — decide it here and record it.
- **Section budget** (Q5 follow-up): a focused site gets one primary call to action and the sections
  that serve it; a comprehensive site gets the full set. Do not build sections the answer excluded.
- **Success signal** (Q31): the primary call to action comes from what the owner says would make the
  site worth it. It exists to cause that, not to be a button.

## 5. Responsive and accessibility requirements (non-negotiable)

These apply to every section and are verified by the agent, not the owner.

**Responsive**

- Design mobile-first: lay out the small screen first, then widen at the documented `min-width`
  breakpoints (literal values in `@media`, listed in `tokens.css`).
- Test at roughly 360px, 768px and 1280px wide. No horizontal scroll at any width.
- Touch targets at least 44px; input text at least ~16px so focus does not trigger browser zoom on
  mobile.
- Every section is in the server-rendered HTML, so hash links work on first load; each anchor target
  declares `scroll-margin-top` from a token and islands reserve their space in CSS (see
  `references/build.md` §3.1).

**Accessibility**

- **Contrast AA:** body text at least 4.5:1, large text at least 3:1, and UI borders/icons at least
  3:1 against their background. Check the actual token pairs used on screen, not the palette in
  isolation, and fix the pair (not just the swatch) when it fails.
- **Keyboard navigation:** every interactive element is reachable and operable by keyboard; focus
  order is logical; focus states are visible; a skip link reaches the main content; dialogs trap
  focus and return it on close.
- **Reduced motion:** honour `prefers-reduced-motion: reduce`. Disable or soften reveal, tilt,
  parallax and typing effects. The page must be complete and readable without any animation. Q16's
  own rule applies: *aesthetics only; accessibility wins.* Reveal effects hide content only under
  the `js` hook class, so the page is complete without JavaScript.
- **Semantics:** one `h1` per page, landmark regions, alt text on meaningful images, labels on
  inputs, and a correct `lang` (and `hreflang`/alternate links between translated routes when the
  language mode is bilingual — see `references/distribute.md` §2).
- Anything the owner listed in Q18 as hated (popups, carousels, autoplaying media) is excluded.
- If an effect the owner asked for cannot be made accessible, drop it or replace it, and tell the
  owner why.

## 6. The wireframe

Produce an **ASCII wireframe of the home page, top to bottom**, from the owner's section order
(Q13) and footer (Q15). Show it to the owner and make it part of gate #1.

Rules:

- One block per section, in the owner's order, labelled with the section name and its anchor id.
- The spotlight block names what appears in the first 5 seconds.
- Note the mobile stacking/order under the wide sketch (one column, nav collapse, CTA placement).
- Drop or add blocks to match the owner's answers; this template is a shape, not a fixed page.

```
┌──────────────────────────────────────────────────┐
│ nav: logo · links · CV/CTA             [theme]   │
├──────────────────────────────────────────────────┤
│ MAIN CHARACTER (#top)                                 │
│   headline …                                     │
│   subline …                     [portrait/visual]│
│   [CTA: Ask about my work]  [CV]                   │
├──────────────────────────────────────────────────┤
│ ABOUT (#about)                                   │
├──────────────────────────────────────────────────┤
│ SKILLS (#skills)                                 │
├──────────────────────────────────────────────────┤
│ EXPERIENCE (#experience)                         │
│   timeline / cards …                             │
├──────────────────────────────────────────────────┤
│ TESTIMONIALS (#testimonials)                     │
├──────────────────────────────────────────────────┤
│ SI (#si) — chat widget/section · JD analysis     │
├──────────────────────────────────────────────────┤
│ FUN LINKS (#fun) · DISCLAIMER (#disclaimer)      │
├──────────────────────────────────────────────────┤
│ CONTACT (#contact)                               │
├──────────────────────────────────────────────────┤
│ FOOTER (#footer)                                 │
└──────────────────────────────────────────────────┘
```

Each block later becomes a real section that declares its anchor id.

## 7. Owner gate #1 — approve the design before building

Present the tokens **and** the wireframe as one proposal, in the owner's language and in outcomes
terms:

- what the visitor sees first and what they remember;
- the colours, fonts and feel, shown as concrete values;
- the section order and the shape of the page.

Then ask plainly for approval. Rules:

- A silence, a maybe, or an unanswered question is **not** approval (`AGENTS.md` §4).
- Revisions before approval are free; iterate until the owner says yes.
- On approval, append a `design-contract` line to `decisions.log`
  (`references/state-layout.md`) recording: the date, that the owner **APPROVED**, a short summary
  of the approved tokens, that the wireframe was accepted as shown, and a pointer to where the
  approved token set lives (`styles/tokens.css`), and the two scope decisions (focus/comprehensive and
  language mode).
- **Build nothing before that line exists.** No section, no scaffold work that assumes a design.
- Later changes to the design are a new change with a new record — never a silent edit of the
  approved contract.

## 8. The original-layout rule

- **Copying the reference layout is allowed but advised against.** Guide the owner toward an
  original design that resonates with them, and say why: an original page reflects this owner's
  answers instead of someone else's site.
- Every section is designed for **this** owner, not stapled on (Non-negotiable 1).
- Inspiration is not a template. When the owner names admired sites (Q19), take **what** they like —
  the quality, the feeling — never the layout.
- **Drift check before building each section:** if the build starts reproducing the reference
  layout, stop, re-derive from the questionnaire answers, and show a revised sketch.
- If a re-derivation changes the approved contract, it goes through gate #1 again and is recorded.
- If the owner explicitly chooses to copy, record that choice in `decisions.log` together with the
  fact that copying was advised against. The owner's choice wins; the record stays honest.
