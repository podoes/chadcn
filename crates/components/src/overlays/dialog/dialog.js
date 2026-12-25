// `closedby` where the browser lacks it, and the guard for typed input.
(() => {
  const fields = (dialog) =>
    [...dialog.querySelectorAll("input:not([type=hidden]), textarea:not([readonly]), select")].filter(
      (field) => field.closest("dialog") === dialog,
    );
  const values = (dialog) =>
    fields(dialog)
      .map((f) => (f.type === "checkbox" || f.type === "radio" ? f.checked : f.value))
      .join("\0");
  const saved = new WeakMap();
  const note = (dialog) => dialog.open && saved.set(dialog, values(dialog));
  document.querySelectorAll("dialog[open]").forEach(note);
  new MutationObserver((changes) => changes.forEach((c) => note(c.target))).observe(document.documentElement, {
    subtree: true,
    attributes: true,
    attributeFilter: ["open"],
  });

  document.addEventListener(
    "cancel",
    (event) => {
      const dialog = event.target;
      const question = dialog.querySelector?.(":scope > dialog[data-cn-discard]");
      if (!question || !event.cancelable || !saved.has(dialog) || values(dialog) === saved.get(dialog)) return;
      event.preventDefault();
      question.returnValue = "";
      question.addEventListener(
        "close",
        () => {
          if (question.returnValue !== "discard") return;
          dialog.querySelectorAll("form").forEach((form) => form.reset());
          // Keeps Datastar's bound signals in step with the reset fields.
          fields(dialog).forEach((f) => ["input", "change"].forEach((t) => f.dispatchEvent(new Event(t, { bubbles: true }))));
          dialog.close();
        },
        { once: true },
      );
      question.showModal();
    },
    true,
  );

  if ("closedBy" in HTMLDialogElement.prototype) return;
  // A click that starts and ends outside sends the same `cancel` Escape sends.
  let pressed = null;
  const outside = (event, dialog) => {
    // A toast moved over the dialog is part of it.
    if (event.target.closest?.(".cn-toasts")) return false;
    const box = dialog.getBoundingClientRect();
    return event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom;
  };
  document.addEventListener("pointerdown", (event) => {
    const dialog = event.target.closest?.('dialog[closedby="any"]');
    pressed = dialog && event.target === dialog && outside(event, dialog) ? dialog : null;
  });
  document.addEventListener("pointerup", (event) => {
    if (pressed && outside(event, pressed) && pressed.dispatchEvent(new Event("cancel", { cancelable: true }))) pressed.close();
    pressed = null;
  });
})();
