// Puts a bare state page into its state: open what is closed, focus what is to be focused.
(() => {
  const state = document.body.dataset.state;
  if (state === "open") {
    document.querySelector("dialog[data-ui]")?.showModal();
    document.querySelector("[popovertarget]")?.click();
  }
  if (state === "open" || state === "focus") {
    document.querySelector("[data-gallery-focus]")?.focus({ focusVisible: true });
  }
})();
