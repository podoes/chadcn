// Shared by the other scripts: popover placement and invoker commands where missing.
(() => {
  const anchored = CSS.supports("position-area", "block-end");
  window.chadcn = {
    // CSS anchor positioning places a popover by itself; tooltips and old browsers need this.
    place(popover, anchor, align = "start", side = "bottom") {
      if (!anchor || (anchored && popover.matches('[role="menu"], [data-cn-anchored]'))) return;
      popover.style.cssText += ";position:fixed;position-area:none;inset:auto;margin:0";
      const a = anchor.getBoundingClientRect();
      const width = popover.offsetWidth;
      const height = popover.offsetHeight;
      const left = align === "center" ? a.left + (a.width - width) / 2 : align === "end" ? a.right - width : a.left;
      const above = a.top - 7 - height;
      const below = a.bottom + 7;
      const top = side === "top" ? (above >= 8 ? above : below) : below + height <= innerHeight - 8 || above < 8 ? below : above;
      popover.style.left = `${Math.max(8, Math.min(left, document.documentElement.clientWidth - width - 8))}px`;
      popover.style.top = `${Math.max(8, top)}px`;
    },
  };
  if ("commandForElement" in HTMLButtonElement.prototype) return;
  document.addEventListener("click", (event) => {
    const button = event.target.closest?.("button[commandfor]");
    const target = button && document.getElementById(button.getAttribute("commandfor"));
    if (!target) return;
    const command = button.getAttribute("command");
    if (command === "show-modal" && !target.open) target.showModal();
    else if (command === "close") target.close();
  });
})();
// A form's request, as Datastar reports it. The form gets `chadcn:request` events, so a save
// bar or a confirm dialog in it can show that it runs and what came of it. The server
// answers by patching the signal `_cnOk: true` or `_cnError: "what went wrong"`.
(() => {
  const answered = new WeakSet();
  document.addEventListener("datastar-fetch", ({ detail: { type, el, argsRaw } }) => {
    const form = el instanceof HTMLFormElement ? el : el.type === "submit" ? el.form : null;
    if (!form) return;
    const send = (state, message) => form.dispatchEvent(new CustomEvent("chadcn:request", { detail: { state, message } }));
    if (type === "started") {
      answered.delete(form);
      send("busy");
      return;
    }
    if (type === "finished") {
      // An HTTP error arrives as a request without a single answer.
      if (!answered.has(form)) send("error", "The server did not confirm. Try again.");
      send("idle");
    } else if (type === "retries-failed") {
      answered.add(form);
      send("error", "The server could not be reached.");
    } else if (type.startsWith("datastar-")) {
      answered.add(form);
      if (type !== "datastar-patch-signals") return;
      let signals;
      try {
        signals = JSON.parse(argsRaw.signals);
      } catch {
        return;
      }
      if (signals._cnError) send("error", String(signals._cnError));
      else if (signals._cnOk) send("ok");
    }
  });
})();
