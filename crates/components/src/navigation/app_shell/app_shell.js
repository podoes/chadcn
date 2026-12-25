// The drawer is a native popover; this keeps focus and the page behind it in step.
(() => {
  const side = (node) => node instanceof Element && node.matches(".cn-shell-side");
  const main = (drawer) => drawer.nextElementSibling;
  // The menu button may be anywhere in the top bar.
  // The menu button is only shown when the sidebar is a drawer.
  const narrow = (drawer) => main(drawer).querySelector(".cn-shell-open").getClientRects().length > 0;

  // Before closing, so that the button can take the focus back.
  document.addEventListener(
    "beforetoggle",
    (event) => {
      if (side(event.target) && event.newState === "closed") main(event.target).inert = false;
    },
    true,
  );
  document.addEventListener(
    "toggle",
    (event) => {
      const drawer = event.target;
      if (!side(drawer) || !drawer.matches(":popover-open")) return;
      if (!narrow(drawer)) return drawer.hidePopover();
      drawer.querySelector(".cn-shell-close").focus();
      main(drawer).inert = true;
    },
    true,
  );
  // A link inside the page (`#…`) does not load a new one, so the drawer closes itself.
  document.addEventListener("click", (event) => {
    const drawer = event.target.closest?.('.cn-shell-side a[href^="#"]')?.closest(".cn-shell-side");
    if (drawer?.matches(":popover-open")) drawer.hidePopover();
  });
  addEventListener("resize", () => {
    document.querySelectorAll(".cn-shell-side:popover-open").forEach((drawer) => narrow(drawer) || drawer.hidePopover());
  });
})();
