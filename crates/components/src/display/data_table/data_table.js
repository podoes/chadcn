// The selection of a data table: all, between two, how many.
(() => {
  const ROOT = '[data-ui="data-table"]';
  const boxes = (root) => [...root.querySelectorAll('tbody .cn-data-pick input')];
  const sync = (root) => {
    const all = root.querySelector("[data-cn-all]");
    if (!all) return;
    const rows = boxes(root);
    const count = rows.filter((box) => box.checked).length;
    all.checked = count > 0 && count === rows.length;
    all.indeterminate = count > 0 && count < rows.length;
    all.disabled = rows.length === 0;
    root.toggleAttribute("data-cn-some", count > 0);
    const says = root.querySelector(".cn-data-count");
    const text = count ? `${count} selected` : "";
    // Writes only what differs, so that the observer below settles.
    if (says.textContent !== text) says.textContent = text;
  };
  const scan = () => document.querySelectorAll(ROOT).forEach(sync);
  scan();
  // Rows the server patched in.
  new MutationObserver((changes) => {
    if (changes.some((c) => c.target.closest?.(ROOT) || [...c.addedNodes].some((n) => n.querySelector?.(ROOT) || n.matches?.(ROOT)))) scan();
  }).observe(document.documentElement, { subtree: true, childList: true });

  const last = new WeakMap();
  document.addEventListener("click", (event) => {
    const root = event.target.closest?.(ROOT);
    if (!root) return;
    if (event.target.closest("[data-cn-none]")) {
      for (const box of boxes(root)) box.checked = false;
      sync(root);
      root.querySelector("[data-cn-all]").focus();
      return;
    }
    const box = event.target;
    if (!box.matches(".cn-data-pick input")) return;
    const rows = boxes(root);
    if (box.hasAttribute("data-cn-all")) for (const row of rows) row.checked = box.checked;
    else {
      const from = rows.indexOf(last.get(root));
      const to = rows.indexOf(box);
      if (event.shiftKey && from >= 0) {
        for (const row of rows.slice(Math.min(from, to), Math.max(from, to) + 1)) row.checked = box.checked;
      }
      last.set(root, box);
    }
    sync(root);
  });
  document.addEventListener("reset", () => setTimeout(scan));
  // Back and forward restore the ticks without an event.
  addEventListener("pageshow", scan);
})();
