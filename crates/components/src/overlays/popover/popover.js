// Places what a button opened where the browser has no anchor positioning.
document.addEventListener(
  "toggle",
  (event) => {
    const panel = event.target;
    if (event.newState !== "open" || !panel.matches?.("[data-cn-anchored]")) return;
    window.chadcn.place(panel, document.querySelector(`[popovertarget="${CSS.escape(panel.id)}"]`), panel.dataset.cnAnchored);
  },
  true,
);
