// Puts a bare state page into its state: open what is closed, focus what is to be focused.
// A wide app shell has no drawer to open, so only a trigger that shows is clicked.
(() => {
  // Frames in one page would take the focus from each other and scroll the page to them, so
  // a frame draws the focus and does not take it.
  if (window !== parent) {
    Element.prototype.scrollIntoView = () => {};
    HTMLInputElement.prototype.select = () => {};
    HTMLElement.prototype.focus = function () {
      document.querySelector(".g-focused")?.classList.remove("g-focused");
      this.classList.add("g-focused");
    };
    for (const dialog of document.querySelectorAll("dialog")) dialog.inert = true;
  }
  const state = document.body.dataset.state;
  const open = state?.startsWith("open");
  if (open || state === "wide") {
    document.querySelector("dialog[data-ui]")?.showModal();
    const trigger = document.querySelector('[popovertarget]:not([popovertargetaction="hide"])');
    if (trigger?.checkVisibility()) trigger.click();
    document.querySelector(".cn-combobox-input, .cn-multi-input")?.click();
  }
  if (open || state === "focus") {
    let target = document.querySelector("[data-gallery-focus]");
    // A select that a script put an input in front of.
    if (target?.hidden) target = target.parentElement.querySelector("[role=combobox]");
    target?.focus({ focusVisible: true });
    if (window !== parent) {
      (target ?? document.querySelector("dialog[open] [autofocus]"))?.focus();
      target?.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    }
  }
})();
document.addEventListener("click", async (event) => {
  const path = event.target.closest?.("[data-copy]");
  if (!path) return;
  await navigator.clipboard.writeText(path.dataset.copy);
  path.textContent = "Copied";
  setTimeout(() => (path.textContent = path.dataset.copy), 1200);
});

// The site: search, the place in the page, and the colours of code.
(() => {
  const current = document.querySelector('#site-drawer .cn-nav-link[aria-current="page"]');
  const list = current?.closest(".cn-sidebar-body");
  if (list) list.scrollTop = current.getBoundingClientRect().top - list.getBoundingClientRect().top - list.clientHeight / 2;

  let asked = 0;
  document.addEventListener("input", async (event) => {
    const theme = event.target.dataset?.gallerySearch;
    if (!theme) return;
    const at = ++asked;
    const answer = await fetch("/search?" + new URLSearchParams({ theme, q: event.target.value }));
    const html = await answer.text();
    // A later letter has been typed, or the window was closed and shows its first list again.
    if (at !== asked || !event.target.closest("dialog").open) return;
    const holder = document.createElement("template");
    holder.innerHTML = html;
    document.getElementById("site-search-results").innerHTML = holder.content.firstElementChild.innerHTML;
  });

  const links = new Map([...document.querySelectorAll(".g-toc a")].map((a) => [a.hash.slice(1), a]));
  const parts = [...links.keys()].map((id) => document.getElementById(id));
  const mark = () => {
    const end = innerHeight + scrollY >= document.documentElement.scrollHeight - 2;
    const now = end ? parts.at(-1) : parts.findLast((part) => part.getBoundingClientRect().top < 120);
    for (const [id, link] of links) id === now?.id ? link.setAttribute("aria-current", "true") : link.removeAttribute("aria-current");
  };
  if (parts.length) {
    addEventListener("scroll", mark, { passive: true });
    mark();
  }

  if (!CSS.highlights) return;
  const RUST = /(?<comment>\/\/.*)|(?<string>"(?:\\.|[^"\\])*")|(?<word>\b(?:use|let|fn|const|static|move|match|if|for|in|crate|impl|true|false)\b)|(?<type>\b[A-Z]\w*[a-z]\w*\b)/g;
  const found = { comment: new Highlight(), string: new Highlight(), word: new Highlight(), type: new Highlight() };
  for (const code of document.querySelectorAll(".g-home .g-setup code, .g-doc .cn-code code")) {
    const text = code.firstChild;
    if (text?.nodeType !== Node.TEXT_NODE || /^(cargo|chadcn) /.test(text.data)) continue;
    for (const match of text.data.matchAll(RUST)) {
      const kind = Object.keys(found).find((name) => match.groups[name] !== undefined);
      const range = new Range();
      range.setStart(text, match.index);
      range.setEnd(text, match.index + match[0].length);
      found[kind].add(range);
    }
  }
  for (const [kind, ranges] of Object.entries(found)) CSS.highlights.set("g-" + kind, ranges);
})();
