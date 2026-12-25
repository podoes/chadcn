// Folders are native <details>; this tells the app when a person opens or closes one.
(() => {
  document.addEventListener(
    "toggle",
    (event) => {
      const folder = event.target;
      // The parser also fires `toggle` for a folder drawn open, so compare with what was drawn.
      if (!(folder instanceof Element) || !folder.matches(".cn-nav-folder") || String(folder.open) === folder.dataset.cnOpen) return;
      folder.dataset.cnOpen = String(folder.open);
      folder.dispatchEvent(new CustomEvent("cn-fold", { bubbles: true, detail: { id: folder.id, open: folder.open } }));
    },
    true,
  );
})();
