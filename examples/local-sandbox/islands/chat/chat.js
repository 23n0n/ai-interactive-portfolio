// Chat island (contact, document pages). Without it the chat form submits `q` and the server
// renders the canned answer into a new page. With it the same request is made with fetch() and
// the answer the server rendered is appended in place, so the answer logic lives only in Rust
// (site_model::chat_answer). CSP: connect-src 'self' covers the request.

function bubble(log, cls, text) {
  const p = document.createElement("p");
  p.className = `chat__msg ${cls}`;
  p.textContent = text;
  log.append(p);
  log.scrollTop = log.scrollHeight;
  return p;
}

async function ask(form, question) {
  const url = new URL(form.getAttribute("action") || location.pathname, location.href);
  url.hash = "";
  url.searchParams.set("q", question);
  const res = await fetch(url, { headers: { accept: "text/html" } });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  const doc = new DOMParser().parseFromString(await res.text(), "text/html");
  const answers = doc.querySelectorAll("#chat .chat__msg--si");
  const last = answers[answers.length - 1];
  if (!last || answers.length < 2) throw new Error("no answer in response");
  return last.textContent.trim();
}

export function init() {
  for (const root of document.querySelectorAll('[data-island="chat"]')) {
    const form = root.querySelector(".chat__form");
    const input = root.querySelector(".chat__input");
    const log = root.querySelector(".chat__log");
    if (!form || !input || !log) continue;
    form.addEventListener("submit", async (event) => {
      const q = input.value.trim();
      if (!q) return;
      event.preventDefault();
      input.value = "";
      bubble(log, "chat__msg--user", q);
      const typing = bubble(log, "chat__msg--si chat__msg--typing", "…");
      try {
        typing.textContent = await ask(form, q);
        typing.classList.remove("chat__msg--typing");
      } catch {
        typing.textContent = "The demo SI could not answer just now. Try again.";
      }
      log.scrollTop = log.scrollHeight;
    });
  }
}

init();
