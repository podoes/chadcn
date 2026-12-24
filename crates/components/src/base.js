// Shared by the other scripts: popover placement and invoker commands where missing.
(() => {
  const anchored = CSS.supports("position-area", "block-end");
  window.chadcn = {
    // CSS anchor positioning places a popover by itself; tooltips and old browsers need this.
    place(popover, anchor, align = "start", side = "bottom") {
      if (!anchor || (anchored && popover.matches('[role="menu"]'))) return;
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
