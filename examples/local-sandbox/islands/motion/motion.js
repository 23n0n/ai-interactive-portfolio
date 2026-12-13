// Motion island (home, CV). Progressive enhancement only: the server already rendered the full
// text and every section, so without this module the page is complete and static.
//   - [data-typewriter]: retypes the role line once it scrolls into view;
//   - .reveal: sections below the fold fade in when they first scroll into view;
//   - [data-print]: shows the print button and wires it to window.print().
// Under prefers-reduced-motion only the print button is enhanced.

const reduced = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

function typewriter(el, speed = 28, startDelay = 300) {
  const text = el.textContent.trim();
  if (!text) return;
  el.setAttribute("aria-label", text);
  const out = document.createElement("span");
  out.setAttribute("aria-hidden", "true");
  const caret = document.createElement("span");
  caret.className = "typewriter-caret";
  caret.setAttribute("aria-hidden", "true");
  el.replaceChildren(out, caret);
  let shown = 0;
  const tick = () => {
    shown += 1;
    out.textContent = text.slice(0, shown);
    if (shown < text.length) window.setTimeout(tick, speed);
    else caret.remove();
  };
  const obs = new IntersectionObserver((entries) => {
    if (entries.some((e) => e.isIntersecting)) {
      obs.disconnect();
      window.setTimeout(tick, startDelay);
    }
  }, { threshold: 0.4 });
  obs.observe(el);
}

function reveal(sections) {
  const obs = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (e.isIntersecting) {
        e.target.classList.remove("is-pending");
        obs.unobserve(e.target);
      }
    }
  }, { threshold: 0.15 });
  for (const s of sections) {
    // Only hide what is still below the fold, so nothing visible ever blinks out.
    if (s.getBoundingClientRect().top > window.innerHeight) {
      s.classList.add("is-pending");
      obs.observe(s);
    }
  }
}

export function init() {
  for (const b of document.querySelectorAll("[data-print]")) {
    b.hidden = false;
    b.addEventListener("click", () => window.print());
  }
  if (reduced() || typeof IntersectionObserver !== "function") return;
  for (const el of document.querySelectorAll("[data-typewriter]")) typewriter(el);
  reveal(document.querySelectorAll(".reveal"));
}

init();
