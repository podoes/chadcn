// The confirm dialog: starts clean each time it opens, holds the action until the name is
// typed, and follows its form's request.
(() => {
  const submit = (form) => [...form.elements].find((element) => element.type === "submit");
  const refresh = (form) => {
    const input = form.querySelector(".cn-confirm-typed");
    const button = submit(form);
    const name = input && form.querySelector(".cn-confirm-name").textContent;
    button.disabled = form.hasAttribute("data-busy") || (!!input && (name === "" || input.value !== name));
  };
  const error = (form, message) => {
    const line = form.querySelector("[role=alert]");
    line.lastElementChild.textContent = message ?? "";
    line.hidden = !message;
  };
  const busy = (form, on) => {
    form.toggleAttribute("data-busy", on);
    if (on) submit(form).setAttribute("aria-busy", "true");
    else submit(form).removeAttribute("aria-busy");
    refresh(form);
  };
  const ready = new WeakSet();
  const scan = () => {
    for (const form of document.querySelectorAll("form.cn-confirm")) {
      if (ready.has(form)) continue;
      ready.add(form);
      // The name a signal fills in arrives after the dialog was made.
      const name = form.querySelector(".cn-confirm-name");
      if (name) new MutationObserver(() => refresh(form)).observe(name, { childList: true, characterData: true, subtree: true });
      refresh(form);
    }
  };
  scan();
  new MutationObserver((changes) => {
    scan();
    for (const { target, attributeName } of changes) {
      const form = attributeName === "open" && target.open && target.querySelector?.("form.cn-confirm");
      if (!form) continue;
      form.reset();
      error(form);
      refresh(form);
    }
  }).observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["open"] });
  document.addEventListener("input", (event) => {
    if (event.target.matches?.(".cn-confirm-typed")) refresh(event.target.form);
  });
  document.addEventListener("chadcn:request", ({ target, detail: { state, message } }) => {
    if (!target.matches("form.cn-confirm")) return;
    if (state === "busy") {
      error(target);
      busy(target, true);
    } else if (state === "idle") busy(target, false);
    else if (state === "error") error(target, message);
    else target.closest("dialog").close();
  }, true);
})();
