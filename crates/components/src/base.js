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
  // Copies `text`; whether it worked. A page served over plain HTTP has no clipboard, but can
  // copy what is selected.
  window.chadcn.copy = async (text) => {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      const back = document.activeElement;
      const area = document.createElement("textarea");
      area.value = text;
      area.readOnly = true;
      area.style.cssText = "position:fixed;opacity:0";
      // Inside an open dialog: what is outside it cannot be selected.
      (back?.closest("dialog") ?? document.body).append(area);
      area.select();
      const done = document.execCommand("copy");
      area.remove();
      back?.focus();
      return done;
    }
  };
  // Ticks marked `data-cn-all` stand for others: `boxes(root, all)` are those of one, or every
  // one of `root`. `after` runs once they agree.
  window.chadcn.tickAll = (ROOT, boxes, after) => {
    const sync = (root) => {
      for (const all of root.querySelectorAll("[data-cn-all]")) {
        const every = [...boxes(root, all)];
        const free = every.filter((box) => !box.matches(":disabled"));
        const some = free.length ? free : every;
        const count = some.filter((box) => box.checked).length;
        all.checked = count > 0 && count === some.length;
        all.indeterminate = count > 0 && count < some.length;
        all.disabled = !free.length;
      }
      after?.(root, [...boxes(root)]);
    };
    const scan = () => document.querySelectorAll(ROOT).forEach(sync);
    const later = () => setTimeout(scan);
    scan();
    new MutationObserver((changes) => {
      if (changes.some((c) => c.target.closest?.(ROOT) || [...c.addedNodes].some((n) => n.matches?.(ROOT) || n.querySelector?.(ROOT)))) scan();
    }).observe(document.documentElement, { subtree: true, childList: true });
    document.addEventListener("change", (event) => {
      const root = event.target.closest?.(ROOT);
      if (!root) return;
      if (event.target.matches("[data-cn-all]")) {
        const on = event.target.checked;
        for (const box of boxes(root, event.target)) {
          if (box.checked === on || box.matches(":disabled")) continue;
          box.checked = on;
          for (const type of ["input", "change"]) box.dispatchEvent(new Event(type, { bubbles: true }));
        }
      }
      sync(root);
    });
    // A reset, a signal and going back set boxes without an event of their own.
    document.addEventListener("reset", later);
    document.addEventListener("datastar-signal-patch", later);
    addEventListener("pageshow", scan);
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
