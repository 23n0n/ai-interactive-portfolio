// Runtime smoke test: boots the real Worker in the local workerd that the pinned Wrangler ships and
// requests every kind of route. `cargo test` runs on the host and cannot see runtime mismatches
// (e.g. the `worker` crate calling a `cloudflare:workers` API an older workerd lacks, which made
// every page answer 500). Run `cargo run -p xtask -- build` first, then `npm test`.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { unstable_startWorker } from "wrangler";

const PAGES = ["/", "/services", "/technologies", "/services/web-frontends", "/cv", "/contact"];
const ASSETS = ["/llms.txt", "/robots.txt", "/sitemap.xml"];

let worker;

// First boot may compile the wasm with LTO from cold: allow minutes. Every request has its own
// deadline, because a Worker that fails to load makes fetch() wait forever.
before(async () => {
  // Runs the `build` command of wrangler.jsonc (worker-build --release); port 0 = any free port,
  // so a busy 8799 does not matter. No watcher, no inspector.
  worker = await unstable_startWorker({
    config: "wrangler.jsonc",
    dev: { server: { port: 0 }, inspector: false, watch: false },
  });
  await worker.ready;
}, { timeout: 900_000 });

after(async () => {
  await worker?.dispose();
}, { timeout: 30_000 });

const get = (path) => worker.fetch(`http://localhost${path}`, {
    redirect: "manual",
    signal: AbortSignal.timeout(30_000),
  });

test("pages render with the CSP and security headers", { timeout: 60_000 }, async () => {
  for (const path of PAGES) {
    const res = await get(path);
    assert.equal(res.status, 200, path);
    assert.match(res.headers.get("content-type") ?? "", /^text\/html/, path);
    assert.match(res.headers.get("content-security-policy") ?? "", /^default-src 'none'/, path);
    assert.equal(res.headers.get("x-content-type-options"), "nosniff", path);
    assert.equal(res.headers.get("x-frame-options"), "DENY", path);
    assert.match(await res.text(), /<html/, path);
  }
});

test("unknown paths get the 404 page", async () => {
  const res = await get("/no-such-page");
  assert.equal(res.status, 404);
  assert.match(res.headers.get("content-security-policy") ?? "", /^default-src 'none'/);
  assert.match(await res.text(), /<html/);
});

test("non-canonical paths redirect", async () => {
  const res = await get("/Services/");
  assert.equal(res.status, 301);
  assert.match(res.headers.get("location") ?? "", /\/services$/);
});

test("static files come from the asset layer", async () => {
  for (const path of ASSETS) {
    const res = await get(path);
    assert.equal(res.status, 200, path);
    await res.arrayBuffer();
  }
});
