// Puts a bare state page into its state: open what is closed, focus what is to be focused.
// A wide app shell has no drawer to open, so only a trigger that shows is clicked.
(() => {
  const state = document.body.dataset.state;
  if (state === "open" || state === "wide") {
    document.querySelector("dialog[data-ui]")?.showModal();
    const trigger = document.querySelector('[popovertarget]:not([popovertargetaction="hide"])');
    if (trigger?.checkVisibility()) trigger.click();
    document.querySelector(".cn-combobox-input")?.click();
  }
  if (state === "open" || state === "focus") {
    const target = document.querySelector("[data-gallery-focus]");
    target?.focus({ focusVisible: true });
    // The overview's frames are inert, or each would take the focus and scroll the page.
    if (window !== parent) {
      target?.classList.add("g-focused");
      target?.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    }
  }
  // One page has one focus, so the overview's focus states wear the focus styles instead.
  for (const tile of document.querySelectorAll('.g-state[data-state="focus"]')) {
    tile.querySelector("[data-gallery-focus]")?.classList.add("g-focused");
  }
})();
document.addEventListener("click", async (event) => {
  const path = event.target.closest?.("[data-copy]");
  if (!path) return;
  await navigator.clipboard.writeText(path.dataset.copy);
  path.textContent = "Copied";
  setTimeout(() => (path.textContent = path.dataset.copy), 1200);
});
