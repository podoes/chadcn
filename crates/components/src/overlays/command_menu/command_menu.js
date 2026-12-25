// The Ctrl K window: the shortcut, and picking a result while the focus stays in the input.
(() => {
  const input = (dialog) => dialog.querySelector(".cn-command-input");
  const options = (dialog) => [...dialog.querySelectorAll('[role="option"]')];
  const selected = (dialog) => dialog.querySelector('[role="option"][aria-selected="true"]');
  // Writes only what differs, so that the observer below settles.
  const set = (node, name, value) => node.getAttribute(name) !== value && node.setAttribute(name, value);
  const select = (dialog, option) => {
    for (const other of options(dialog)) set(other, "aria-selected", String(other === option));
    if (option) set(input(dialog), "aria-activedescendant", option.id);
    else input(dialog).removeAttribute("aria-activedescendant");
    option?.scrollIntoView({ block: "nearest" });
  };

  // Closed, it forgets what was typed and lists what it first listed.
  const first = new WeakMap();
  document.addEventListener(
    "close",
    (event) => {
      const dialog = event.target;
      if (!dialog.matches?.("dialog.cn-command")) return;
      input(dialog).value = input(dialog).defaultValue;
      const results = dialog.querySelector(".cn-command-results");
      if (first.has(results)) results.innerHTML = first.get(results);
      select(dialog, options(dialog)[0]);
    },
    true,
  );

  // Opening, and results patched in by the server.
  new MutationObserver((changes) => {
    for (const dialog of document.querySelectorAll("dialog.cn-command[open]")) {
      const opened = changes.some((c) => c.target === dialog && c.attributeName === "open");
      if (opened) {
        const results = dialog.querySelector(".cn-command-results");
        if (!first.has(results)) first.set(results, results.innerHTML);
        input(dialog).select();
      }
      select(dialog, (!opened && selected(dialog)) || options(dialog)[0]);
    }
  }).observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["open", "id", "aria-selected"] });

  document.addEventListener("keydown", (event) => {
    // Autofill sends a keydown without a key.
    if (!event.key) return;
    if (event.key.toLowerCase() === "k" && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey) {
      const dialog = document.querySelector("dialog.cn-command");
      if (!dialog) return;
      event.preventDefault();
      if (dialog.open) dialog.close();
      // Another question is open: it has to be answered first.
      else if (!document.querySelector("dialog:modal")) dialog.showModal();
      return;
    }
    if (!event.target.matches?.(".cn-command-input") || event.isComposing) return;
    const dialog = event.target.closest("dialog");
    const list = options(dialog);
    const at = list.indexOf(selected(dialog));
    if (event.key === "ArrowDown") select(dialog, list[(at + 1) % list.length]);
    else if (event.key === "ArrowUp") select(dialog, list.at(Math.max(at, 0) - 1));
    else if (event.key === "Enter") {
      const form = event.target.form;
      if (list[at]) list[at].click();
      else if (form.hasAttribute("action")) form.requestSubmit();
    } else return;
    event.preventDefault();
  });

  document.addEventListener("mousemove", (event) => {
    const option = event.target.closest?.('.cn-command [role="option"]');
    if (option && option.getAttribute("aria-selected") !== "true") select(option.closest("dialog"), option);
  });

  // A picked result closes the window, which gives the focus back.
  document.addEventListener("click", (event) => {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.target.closest?.('.cn-command [role="option"]')?.closest("dialog").close();
  });
})();
