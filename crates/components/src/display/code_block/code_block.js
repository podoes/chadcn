// Copies the text of a code block; selects it where the clipboard is not allowed.
(() => {
  document.addEventListener("click", async (event) => {
    const button = event.target.closest?.("[data-cn-copy]");
    if (!button) return;
    const block = button.closest(".cn-code");
    const code = block.querySelector("code");
    const status = block.querySelector("[role=status]");
    const label = button.querySelector("span");
    let said = "Copied";
    try {
      await navigator.clipboard.writeText(code.textContent);
    } catch {
      // A page served over plain HTTP has no clipboard.
      getSelection().selectAllChildren(code);
      said = "Selected";
    }
    status.textContent = said === "Copied" ? said : "Selected; press Ctrl+C to copy";
    label.textContent = said;
    clearTimeout(button.cnTimer);
    button.cnTimer = setTimeout(() => {
      label.textContent = "Copy";
      status.textContent = "";
    }, 2000);
  });
})();
