// Keeps a log at its newest line while lines arrive, unless the reader scrolled up, and runs
// its tools: Follow, Copy, the levels and the search.
(() => {
  const states = new WeakMap();
  const logs = document.getElementsByClassName("cn-log");
  const atEnd = (log) => log.scrollHeight - log.scrollTop - log.clientHeight < 8;
  const end = (log) => {
    log.scrollTop = log.scrollHeight;
    states.get(log).top = log.scrollTop;
  };
  // Lines that come into view get their real height a frame later.
  const follow = (log) => {
    end(log);
    requestAnimationFrame(() => requestAnimationFrame(() => states.get(log).follow && end(log)));
  };
  const panel = (log) => log.closest(".cn-log-panel");
  const setFollow = (log, on) => {
    states.get(log).follow = on;
    const box = panel(log)?.querySelector("[data-cn-log-follow]");
    if (box) box.checked = on;
  };
  const weight = (line) =>
    line.classList.contains("cn-log-error") ? 3 : line.classList.contains("cn-log-warn") ? 2 : line.classList.contains("cn-log-debug") ? 0 : 1;
  const LEAST = { info: 1, warn: 2, error: 3 };
  // Hides the `lines` that the level or the search leaves out; `all` when they are every line.
  const sift = (log, lines, all) => {
    const state = states.get(log);
    let shown = 0;
    for (const line of lines) {
      if (!line.classList?.contains("cn-log-line")) continue;
      const keep = weight(line) >= state.least && (!state.words || line.textContent.toLowerCase().includes(state.words));
      if (line.hidden === keep) line.hidden = !keep;
      if (keep) shown += 1;
    }
    const none = panel(log)?.querySelector(".cn-log-none");
    if (none && (all || shown)) none.hidden = shown > 0 || !log.childElementCount;
  };
  const read = (log) => {
    const state = states.get(log);
    const tools = panel(log);
    state.least = LEAST[tools?.querySelector(".cn-segment-input:checked")?.value] ?? 0;
    state.words = tools?.querySelector(".cn-search-input")?.value.trim().toLowerCase() ?? "";
    sift(log, log.children, true);
    if (state.follow) follow(log);
  };
  const live = (log) => {
    const status = panel(log)?.querySelector(".cn-log-live");
    const word = log.hasAttribute("data-cn-ended") ? "Ended" : "Live";
    if (status && status.textContent !== word) status.textContent = word;
  };
  const resized = new ResizeObserver((entries) => {
    for (const { target } of entries) if (states.get(target).follow) follow(target);
  });
  const arm = (log) => {
    if (states.has(log)) return;
    const state = { follow: true, top: 0, least: 0, words: "" };
    states.set(log, state);
    log.addEventListener("scroll", () => {
      // Only moving up means the reader left the end: new lines never move it up.
      if (atEnd(log)) setFollow(log, true);
      else if (log.scrollTop < state.top) setFollow(log, false);
      state.top = log.scrollTop;
    }, { passive: true });
    resized.observe(log);
    follow(log);
    read(log);
    live(log);
  };
  for (const log of logs) arm(log);
  new MutationObserver((records) => {
    for (const log of logs) arm(log);
    const grown = new Set();
    for (const { type, target, addedNodes } of records) {
      const log = target.closest?.(".cn-log");
      if (!log) continue;
      if (type === "attributes") live(log);
      else {
        grown.add(log);
        const state = states.get(log);
        if (target === log && (state.least || state.words)) sift(log, addedNodes, false);
      }
    }
    for (const log of grown) if (states.get(log).follow) follow(log);
  }).observe(document.documentElement, { childList: true, subtree: true, attributeFilter: ["data-cn-ended"] });
  const logOf = (event, selector) => event.target.closest?.(selector)?.closest(".cn-log-panel")?.querySelector(".cn-log");
  let typing;
  document.addEventListener("input", (event) => {
    const log = logOf(event, ".cn-log-bar .cn-search-input");
    if (!log) return;
    clearTimeout(typing);
    typing = setTimeout(() => read(log), 120);
  });
  document.addEventListener("change", (event) => {
    const levels = logOf(event, ".cn-log-bar .cn-segment-input");
    if (levels) read(levels);
    const log = logOf(event, "[data-cn-log-follow]");
    if (!log) return;
    setFollow(log, event.target.checked);
    if (event.target.checked) follow(log);
  });
  document.addEventListener("click", async (event) => {
    const log = logOf(event, "[data-cn-log-copy]");
    if (!log) return;
    const button = event.target.closest("[data-cn-log-copy]");
    const lines = [...log.querySelectorAll(".cn-log-line:not([hidden])")].map((line) => line.textContent);
    const done = await window.chadcn.copy(lines.join("\n"));
    const label = button.querySelector("span");
    label.textContent = done ? "Copied" : "Not copied";
    clearTimeout(button.cnTimer);
    button.cnTimer = setTimeout(() => {
      label.textContent = "Copy";
    }, 2000);
  });
})();
