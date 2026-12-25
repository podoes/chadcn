// Keeps a log at its newest line while lines arrive, unless the reader scrolled up.
(() => {
  const states = new WeakMap();
  const logs = document.getElementsByClassName("cn-log");
  const atEnd = (log) => log.scrollHeight - log.scrollTop - log.clientHeight < 8;
  const end = (log) => {
    log.scrollTop = log.scrollHeight;
  };
  // Lines that come into view get their real height a frame later.
  const follow = (log) => {
    end(log);
    requestAnimationFrame(() => requestAnimationFrame(() => states.get(log).follow && end(log)));
  };
  const resized = new ResizeObserver((entries) => {
    for (const { target } of entries) if (states.get(target).follow) follow(target);
  });
  const arm = (log) => {
    if (states.has(log)) return;
    const state = { follow: true, top: 0 };
    states.set(log, state);
    log.addEventListener("scroll", () => {
      // Only moving up means the reader left the end: new lines never move it up.
      if (atEnd(log)) state.follow = true;
      else if (log.scrollTop < state.top) state.follow = false;
      state.top = log.scrollTop;
    }, { passive: true });
    resized.observe(log);
    follow(log);
  };
  for (const log of logs) arm(log);
  new MutationObserver((records) => {
    for (const log of logs) arm(log);
    const grown = new Set();
    for (const { target } of records) {
      const log = target.closest?.(".cn-log");
      if (log) grown.add(log);
    }
    for (const log of grown) if (states.get(log).follow) follow(log);
  }).observe(document.documentElement, { childList: true, subtree: true });
})();
