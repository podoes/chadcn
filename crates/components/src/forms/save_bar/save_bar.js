// Shows a save bar while its form differs from the snapshot, and follows the form's request.
(() => {
  const bars = (form) => form.querySelectorAll(".cn-save-bar");
  const refresh = (bar) => {
    if (bar.cnNow === undefined) return;
    bar.cnSaved ??= bar.cnNow;
    const saved = JSON.parse(bar.cnSaved);
    const changed = JSON.parse(bar.cnNow).filter((value, at) => JSON.stringify(value) !== JSON.stringify(saved[at])).length;
    if (changed && !bar.hasAttribute("data-dirty")) bar.querySelector("[role=status]").textContent = "Unsaved changes";
    if (!changed) bar.querySelector("[role=status]").textContent = "";
    bar.toggleAttribute("data-dirty", changed > 0);
    bar.querySelector(".cn-save-count").textContent = changed === 1 ? "1 change" : `${changed} changes`;
  };
  const error = (bar, message) => {
    const line = bar.querySelector("[role=alert]");
    line.lastElementChild.textContent = message ?? "";
    line.hidden = !message;
  };
  const busy = (bar, on) => {
    const save = bar.querySelector("button[type=submit]");
    bar.toggleAttribute("data-busy", on);
    save.disabled = on;
    if (on) save.setAttribute("aria-busy", "true");
    else save.removeAttribute("aria-busy");
    save.lastElementChild.textContent = on ? "Saving…" : "Save changes";
  };
  document.addEventListener("chadcn:values", (event) => refresh(event.target));
  // Datastar may have run before this script.
  document.querySelectorAll(".cn-save-bar").forEach(refresh);
  document.addEventListener("chadcn:discard", (event) => bars(event.target).forEach((bar) => error(bar)), true);
  document.addEventListener("chadcn:request", ({ target, detail: { state, message } }) => {
    for (const bar of bars(target)) {
      if (state === "busy") {
        // What is sent: edits made while it runs stay unsaved.
        bar.cnSent = bar.cnNow;
        error(bar);
        busy(bar, true);
      } else if (state === "idle") busy(bar, false);
      else if (state === "error") error(bar, message);
      else {
        bar.cnSaved = bar.cnSent;
        refresh(bar);
      }
    }
  }, true);

  // A form that is submitted by the browser leaves on purpose; other forms' changes do not.
  let submitted = null;
  document.addEventListener("submit", (event) => {
    if (!event.defaultPrevented) submitted = event.target;
  });
  addEventListener("pageshow", () => (submitted = null));
  addEventListener("beforeunload", (event) => {
    const dirty = [...document.querySelectorAll(".cn-save-bar[data-dirty]:not([data-busy])")];
    // A bar no signal has reported to, as in a static page, has nothing to lose.
    if (dirty.some((bar) => bar.cnNow !== undefined && bar.closest("form") !== submitted)) event.preventDefault();
  });
})();
