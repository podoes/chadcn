// Puts a bare state page into its state: open what is closed, focus what is to be focused.
(() => {
  const state = document.body.dataset.state;
  if (state === "open") {
    document.querySelector("dialog[data-ui]")?.showModal();
    document.querySelector('[popovertarget]:not([popovertargetaction="hide"])')?.click();
    document.querySelector(".cn-combobox-input")?.click();
  }
  if (state === "open" || state === "focus") {
    document.querySelector("[data-gallery-focus]")?.focus({ focusVisible: true });
  }
})();
document.addEventListener("click", async (event) => {
  const path = event.target.closest?.("[data-copy]");
  if (!path) return;
  await navigator.clipboard.writeText(path.dataset.copy);
  path.textContent = "Copied";
  setTimeout(() => (path.textContent = path.dataset.copy), 1200);
});
