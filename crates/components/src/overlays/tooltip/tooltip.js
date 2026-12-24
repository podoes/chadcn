// Shows a tooltip on hover and focus; Escape hides it.
(() => {
  let open = null;
  let closing;
  const hide = () => {
    if (open?.isConnected && open.matches(":popover-open")) open.hidePopover();
    open = null;
  };
  const show = (root) => {
    clearTimeout(closing);
    const tip = root.querySelector(":scope > .cn-tooltip");
    if (tip === open) return;
    hide();
    const control = root.firstElementChild;
    if (control.getAttribute("aria-label") !== tip.textContent) control.setAttribute("aria-describedby", tip.id);
    tip.showPopover();
    window.chadcn.place(tip, control, "center", "top");
    open = tip;
  };
  const root = (event) => event.target.closest?.(".cn-tooltip-root");
  document.addEventListener("pointerover", (event) => root(event) && show(root(event)));
  document.addEventListener("focusin", (event) => root(event) && event.target.matches(":focus-visible") && show(root(event)));
  // The delay lets the pointer travel onto the tooltip itself.
  document.addEventListener("pointerout", (event) => {
    if (root(event) && !root(event).contains(event.relatedTarget)) closing = setTimeout(hide, 120);
  });
  document.addEventListener("focusout", (event) => root(event) && hide());
  document.addEventListener("click", (event) => root(event) && hide());
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && open) {
      event.preventDefault();
      hide();
    }
  });
})();
