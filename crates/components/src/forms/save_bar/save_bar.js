// Shows a save bar while its form differs from the snapshot, and follows the form's request.
(() => {
  const bars = (form) => form.querySelectorAll(".cn-save-bar");
  const refresh = (bar) => {
    if (bar.cnNow === undefined) return;
    bar.cnSaved ??= bar.cnNow;
    const saved = JSON.parse(bar.cnSaved);
    const changed = JSON.parse(bar.cnNow).filter((value, at) => JSON.stringify(value) !== JSON.stringify(saved[at])).length;
    if (changed && !bar.hasAttribute("data-dirty")) bar.querySelector("[role=status]").textContent = "Unsaved changes";
    if (!changed) bar.querySelector("[role=status]").textContent = "";
    bar.toggleAttribute("data-dirty", changed > 0);
    bar.querySelector(".cn-save-count").textContent = changed === 1 ? "1 change" : `${changed} changes`;
  };
  const error = (bar, message) => {
    // A line a signal fills is Datastar's.
    const line = bar.querySelector(".cn-save-said");
    if (!line) return;
A
    line.lastElementChild.textContent = message ?? "";
    line.hidden = !message;
  };
  const busy = (bar, on) => {
    const save = bar.querySelector("button[type=submit]");
    bar.toggleAttribute("data-busy", on);
    save.disabled = on;
    if (on) save.setAttribute("aria-busy", "true");
    else save.removeAttribute("aria-busy");
    bar.cnLabel ??= save.lastElementChild.textContent;
    save.lastElementChild.textContent = on ? "Saving…" : bar.cnLabel;
  };
  document.addEventListener("chadcn:values", (event) => refresh(event.target));
  // Datastar may have run before this script.
  document.querySelectorAll(".cn-save-bar").forEach(refresh);
  document.addEventListener("chadcn:discard", (event) => bars(event.target).forEach((bar) => error(bar)), true);
  document.addEventListener("chadcn:request", ({ target, detail: { state, message } }) => {
    for (const bar of bars(target)) {
      if (state === "busy") {
        // What is sent: edits made while it runs stay unsaved.
        bar.cnSent = bar.cnNow;
        bar.cnTyped = false;
        error(bar);
        busy(bar, true);
      } else if (state === "idle") busy(bar, false);
      else if (state === "error") error(bar, message);
      else {
        // Nobody typed meanwhile: what is there now is what the server holds, its own
        // corrections included.
        bar.cnSaved = bar.cnTyped ? bar.cnSent : bar.cnNow;
        refresh(bar);
      }
    }
  }, true);

  for (const type of ["input", "change"]) {
    document.addEventListener(type, (event) => {
      const form = event.isTrusted && event.target.form;
      if (form) bars(form).forEach((bar) => (bar.cnTyped = true));
    }, true);
  }

  const unsaved = () =>
    [...document.querySelectorAll(".cn-save-bar[data-dirty]:not([data-busy])")].filter((bar) => bar.cnNow !== undefined);

  // The question before the changes on screen are thrown away, made when first needed.
  const ask = () => {
    let dialog = document.getElementById("cn-leave");
    if (!dialog) {
      document.body.insertAdjacentHTML(
        "beforeend",
        '<dialog data-ui="dialog" id="cn-leave" class="cn-dialog cn-dialog-small" closedby="any" aria-labelledby="cn-leave-title" aria-describedby="cn-leave-text">' +
          '<header class="cn-dialog-head"><div><h2 id="cn-leave-title" class="cn-dialog-title">Discard changes?</h2>' +
          '<p id="cn-leave-text" class="cn-dialog-text">What you changed has not been saved.</p></div></header>' +
          '<form method="dialog" class="cn-dialog-foot">' +
          '<button class="cn-button cn-button-secondary" value="keep" autofocus>Keep editing</button>' +
          '<button class="cn-button cn-button-danger-solid" value="discard">Discard</button></form></dialog>',
      );
      dialog = document.body.lastElementChild;
    }
    return new Promise((done) => {
      dialog.returnValue = "";
      dialog.addEventListener("close", () => done(dialog.returnValue === "discard"), { once: true });
      dialog.showModal();
    });
  };
  // For an app that moves between pages itself.
  Object.assign((window.chadcn ||= {}), { unsaved: () => unsaved().length > 0, ask });

  // A link on this page asks first. An app that loads pages itself takes `chadcn:leave`.
  let leaving = false;
  document.addEventListener("click", (event) => {
    const link = event.target.closest?.("a[href]");
    if (!link || event.defaultPrevented || event.button || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (link.target || link.hasAttribute("download") || link.origin !== location.origin || !unsaved().length) return;
    if (link.hash && link.pathname + link.search === location.pathname + location.search) return;
    event.preventDefault();
    ask().then((discard) => {
      if (!discard) return;
      leaving = true;
      const go = new CustomEvent("chadcn:leave", { cancelable: true, detail: { href: link.href } });
      if (document.dispatchEvent(go)) location.assign(link.href);
      else leaving = false;
    });
  });

  // A form that is submitted by the browser leaves on purpose; other forms' changes do not.
  let submitted = null;
  document.addEventListener("submit", (event) => {
    if (!event.defaultPrevented) submitted = event.target;
  });
  addEventListener("pageshow", () => {
    submitted = null;
    leaving = false;
  });
  addEventListener("beforeunload", (event) => {
    // A bar no signal has reported to, as in a static page, has nothing to lose.
    if (!leaving && unsaved().some((bar) => bar.closest("form") !== submitted)) event.preventDefault();
  });
})();
