// Shows or hides the password before a reveal button.
document.addEventListener("click", (event) => {
  const button = event.target.closest?.("[data-cn-reveal]");
  if (!button) return;
  const input = button.previousElementSibling;
  const show = input.type === "password";
  input.type = show ? "text" : "password";
  button.setAttribute("aria-pressed", String(show));
  button.setAttribute("aria-label", show ? "Hide password" : "Show password");
});
// Copy fields and secrets: a read-only box as tall as its value.
(() => {
  const fit = (box) => {
    if (CSS.supports("field-sizing", "content")) return;
    box.style.height = "auto";
    if (box.value) box.style.height = `${box.scrollHeight + 2}px`;
  };
  document.querySelectorAll("textarea.cn-value").forEach(fit);

  document.addEventListener("click", async (event) => {
    const button = event.target.closest?.("[data-cn-copy-value]");
    if (!button) return;
    const box = button.previousElementSibling;
    let copied = true;
    try {
      // Plain HTTP has no clipboard: this throws, and the selection is copied instead.
      await navigator.clipboard.writeText(box.value);
    } catch {
      box.select();
      copied = document.execCommand("copy");
      if (copied) getSelection().removeAllRanges();
    }
    const label = button.querySelector("span");
    label.textContent = copied ? "Copied" : "Selected";
    button.nextElementSibling.textContent = copied ? "Copied" : "Selected; press Ctrl+C to copy";
    clearTimeout(button.cnTimer);
    button.cnTimer = setTimeout(() => {
      label.textContent = "Copy";
      button.nextElementSibling.textContent = "";
    }, 2000);
  });

  const set = (button, value) => {
    const box = button.previousElementSibling;
    box.value = value;
    fit(box);
    const shown = value !== "";
    button.setAttribute("aria-pressed", String(shown));
    const name = button.getAttribute("aria-label").replace(/^\S+ /, "");
    button.setAttribute("aria-label", `${shown ? "Hide" : "Show"} ${name}`);
  };
  const hide = (button) => {
    button.cnRequest?.abort();
    button.cnRequest = null;
    button.removeAttribute("aria-busy");
    set(button, "");
  };
  document.addEventListener("click", async (event) => {
    const button = event.target.closest?.("[data-cn-secret]");
    if (!button) return;
    // Pressed again while it loads or is shown: hide.
    if (button.cnRequest || button.getAttribute("aria-pressed") === "true") return hide(button);
    const error = button.closest(".cn-field").querySelector(":scope > [role=alert]:last-child");
    error.hidden = true;
    const request = (button.cnRequest = new AbortController());
    button.setAttribute("aria-busy", "true");
    try {
      const reply = await fetch(button.dataset.cnSecret, { method: "POST", cache: "no-store", signal: request.signal });
      // A sign-in page reached by a redirect is not the secret.
      if (!reply.ok || reply.redirected || !reply.headers.get("content-type")?.startsWith("text/plain")) throw new Error();
      const secret = await reply.text();
      if (button.cnRequest === request) set(button, secret);
    } catch {
      if (button.cnRequest !== request) return;
      error.lastElementChild.textContent = "It could not be shown. Try again.";
      error.hidden = false;
    }
    if (button.cnRequest === request) {
      button.cnRequest = null;
      button.removeAttribute("aria-busy");
    }
  });
  // A page kept for the back button must not keep a secret.
  addEventListener("pagehide", () => document.querySelectorAll("[data-cn-secret]").forEach(hide));
})();
