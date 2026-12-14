# Third-party notices

Everything authored in this repository is released under the
[Unlicense](LICENSE): public domain, no attribution required. This file marks the boundary of that
dedication — material that is **not the authors' to release**, and the obligation each piece carries. A
public-domain dedication cannot reach code someone else wrote, so it is recorded here instead of
being silently covered.

| Piece | Licence | Where |
|---|---|---|
| The demo's Rust dependencies (not vendored) | MIT OR Apache-2.0 / Apache-2.0 | `examples/local-sandbox/Cargo.toml` |
| Libron typeface (bundled) | OFL 1.1, Reserved Font Name | `examples/local-sandbox/public/fonts/` |
| Recorded model output | provider terms | `evals/**/runs/*.json` |

No file in the tree is copied from a third party, apart from the font files listed below.

## Dependencies — not vendored

No crate source is tracked, so no library code ships from this repository; the demo resolves its
crates from crates.io when it is built, pinned by the lockfile the build writes. Licences below are
read from each crate's own `Cargo.toml`; versions are the ones the demo's workspace manifest asks
for, and the lockfile records what was actually resolved. They matter to anyone who **distributes a
built Worker**, because the compiled WebAssembly carries their code: `worker` is under Apache-2.0
only, and Apache-2.0 requires its `LICENSE` and any `NOTICE` to accompany a distribution; the
dual-licensed crates may be taken under either term.

| Crate | Requested version | Licence |
|---|---|---|
| `askama` | 0.16.1 | MIT OR Apache-2.0 |
| `worker` (workers-rs) | 0.9.0 | Apache-2.0 |
| `sha2` (build tooling only, not in the Worker) | 0.10 | MIT OR Apache-2.0 |

A site built with this kit vendors third-party browser code — for example the admin editor's
ProseMirror-based core — in its own repository, with each package's licence file kept beside the
vendored copy. That obligation belongs to the site's repository; nothing of the kind is vendored
here.

## Fonts — Libron, redistributed under the OFL

`examples/local-sandbox/public/fonts/` holds the Libron webfont build (v0.31: Regular, Italic, Bold,
BoldItalic, WOFF2) by Nico Verbruggen, taken unmodified from the upstream release. The four files
travel with the repo, so the **OFL notice travels with them** and is shipped beside them as
`examples/local-sandbox/public/fonts/OFL.txt`.

Libron is itself a modified Newsreader → Readerly; the upstream copyright lines name all three, and
they are reproduced verbatim in that notice. Upstream versions carry the **Reserved Font Name
"Libron"**, so a *modified* copy must be renamed — this repo ships the build unmodified and keeps the
name, and anyone forking it must do the same or rename. A subset woff2 cut from these files for a
site is a modification under the OFL and must carry a different name. The OFL also forbids selling
the font on its own. The demo makes no third-party font request at runtime.

## Recorded model output

`evals/**/runs/*.json` hold responses recorded from a model provider while benchmarking this skill.
They are measurement records, not authored prose, and the provider's terms govern their use; they are
listed here because they are the only third-party-authored text in the tree.

## Reporting a gap

If something here is missing its notice, or is listed as third-party and should not be, open an issue.
