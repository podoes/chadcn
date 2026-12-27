// Menu keyboard behaviour; opening and closing is the native popover.
(() => {
  const menu = (node) => node instanceof Element && node.matches('.cn-menu[role="menu"]');
  const trigger = (m) => document.querySelector(`[popovertarget="${CSS.escape(m.id)}"]`);
  const items = (m) => [...m.querySelectorAll('[role="menuitem"]:not([aria-disabled="true"]):not(:disabled)')];
  // Where the arrow keys enter: the last item when opened with ArrowUp.
  let fromEnd = false;

  document.addEventListener(
    "toggle",
    (event) => {
      const m = event.target;
      if (!menu(m)) return;
      const open = event.newState === "open";
      trigger(m)?.setAttribute("aria-expanded", String(open));
      if (!open) return;
      // Items the app drew itself.
      for (const item of m.querySelectorAll(".cn-menu-item:not([role])")) {
        item.setAttribute("role", "menuitem");
        item.tabIndex = -1;
      }
      window.chadcn.place(m, trigger(m), m.classList.contains("cn-menu-end") ? "end" : "start");
      items(m).at(fromEnd ? -1 : 0)?.focus();
      fromEnd = false;
    },
    true,
  );

  document.addEventListener("keydown", (event) => {
    const target = event.target;
    const button = target.closest?.('[aria-haspopup="menu"][popovertarget]');
    if (button && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
      event.preventDefault();
      fromEnd = event.key === "ArrowUp";
      document.getElementById(button.getAttribute("popovertarget")).showPopover({ source: button });
      return;
    }
    const m = target.closest?.('.cn-menu[role="menu"]');
    if (!m) return;
    if (event.key === "Tab") return m.hidePopover();
    const list = items(m);
    const at = list.indexOf(target);
    let to;
    if (event.key === "ArrowDown") to = list[(at + 1) % list.length];
    else if (event.key === "ArrowUp") to = list.at(at - 1);
    else if (event.key === "Home") to = list[0];
    else if (event.key === "End") to = list.at(-1);
    else if (event.key.length === 1 && event.key.trim() && !event.ctrlKey && !event.metaKey && !event.altKey) {
      const letter = event.key.toLowerCase();
      to = [...list.slice(at + 1), ...list].find((item) => item.textContent.trim().toLowerCase().startsWith(letter));
    } else return;
    event.preventDefault();
    to?.focus();
  });

  const pressed = (event) => event.target.closest?.('.cn-menu [role="menuitem"], .cn-menu .cn-menu-item');
  // Asked before the item's own handler, which may mark it busy and so disabled.
  let off = false;
  document.addEventListener(
    "click",
    (event) => {
      off = pressed(event)?.getAttribute("aria-disabled") === "true";
      if (off) event.preventDefault();
    },
    true,
  );
  document.addEventListener("click", (event) => {
    const item = pressed(event);
    if (!item || off) return;
    const m = item.closest(".cn-menu");
    const opener = item.getAttribute("command") === "show-modal" ? document.getElementById(item.getAttribute("commandfor")) : null;
    m.hidePopover();
    // The dialog would give focus back to a hidden item; give it to the menu's button.
    opener?.addEventListener("close", () => trigger(m)?.focus(), { once: true });
  });
})();
