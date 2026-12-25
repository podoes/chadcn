// The combobox pattern over a native select: the input filters, the list is built from the
// select's options each time, and the select keeps the value.
(() => {
  const parts = (root) => ({
    select: root.querySelector("select"),
    input: root.querySelector(".cn-combobox-input"),
    popup: root.querySelector(".cn-combobox-popup"),
    list: root.querySelector(".cn-combobox-list"),
  });
  const isOpen = (popup) => popup.matches(":popover-open");
  const options = (list) => [...list.querySelectorAll('[role="option"]')];
  const active = (list) => list.querySelector("[data-cn-active]");

  // The input reads what the select has; a picked value the server's reply left out stays.
  const sync = (root) => {
    const { select, input, popup } = parts(root);
    const kept = root.cnPicked;
    // A server's reply replaces the options, the empty one too.
    if (!select.querySelector('option[value=""]')) select.prepend(new Option(input.placeholder, ""));
    if (kept && !select.querySelector(`option[value="${CSS.escape(kept.value)}"]:not([data-cn-kept])`)) {
      if (!select.querySelector("option[data-cn-kept]")) {
        const option = new Option(kept.text, kept.value);
        option.hidden = true;
        option.dataset.cnKept = "";
        select.append(option);
      }
    } else select.querySelector("option[data-cn-kept]")?.remove();
    const value = kept?.value ?? select.querySelector("option[selected]")?.value ?? "";
    if (select.value !== value) select.value = value;
    input.disabled = select.disabled;
    input.setCustomValidity(input.required && !select.value ? "Choose an option." : "");
    if (!isOpen(popup)) input.value = select.value ? select.selectedOptions[0].textContent : "";
  };

  const activate = (root, option) => {
    const { input, list } = parts(root);
    active(list)?.removeAttribute("data-cn-active");
    if (!option) return input.removeAttribute("aria-activedescendant");
    option.setAttribute("data-cn-active", "");
    input.setAttribute("aria-activedescendant", option.id);
    option.scrollIntoView({ block: "nearest" });
  };

  const place = (root) => {
    const { input, popup } = parts(root);
    popup.style.width = `${input.offsetWidth}px`;
    window.chadcn.place(popup, input);
  };

  const build = (root) => {
    const { select, input, popup, list } = parts(root);
    const query = popup.hasAttribute("data-cn-remote") || !root.cnTyped ? "" : input.value.trim().toLowerCase();
    let at = 0;
    const row = (option, group) => {
      const detail = option.dataset.cnDetail ?? "";
      if (option.value === "" || option.hidden || !`${option.textContent} ${detail} ${group}`.toLowerCase().includes(query)) return null;
      const item = document.createElement("div");
      item.id = `${select.id}-option-${at++}`;
      item.className = "cn-combobox-option";
      item.setAttribute("role", "option");
      item.setAttribute("aria-selected", String(option.value === select.value));
      if (option.disabled) item.setAttribute("aria-disabled", "true");
      item.dataset.cnValue = option.value;
      item.append(Object.assign(document.createElement("span"), { textContent: option.textContent }));
      if (detail) item.append(Object.assign(document.createElement("small"), { textContent: detail }));
      return item;
    };
    const rows = [...select.children].flatMap((child) => {
      if (child.tagName !== "OPTGROUP") return row(child, "") ?? [];
      const inside = [...child.children].map((option) => row(option, child.label)).filter(Boolean);
      if (!inside.length) return [];
      const group = document.createElement("div");
      group.setAttribute("role", "group");
      group.setAttribute("aria-label", child.label);
      const title = Object.assign(document.createElement("div"), { className: "cn-combobox-group", textContent: child.label });
      title.setAttribute("aria-hidden", "true");
      group.append(title, ...inside);
      return group;
    });
    list.replaceChildren(...rows);
    root.querySelector(".cn-combobox-empty").textContent = options(list).length ? "" : "No matches";
    const usable = options(list).filter((item) => !item.hasAttribute("aria-disabled"));
    activate(root, usable.find((item) => item.getAttribute("aria-selected") === "true" && !root.cnTyped) ?? usable[0]);
  };

  const open = (root) => {
    const { input, popup } = parts(root);
    if (isOpen(popup) || input.disabled) return;
    popup.showPopover();
    input.setAttribute("aria-expanded", "true");
    build(root);
    place(root);
  };

  const close = (root) => {
    const { input, popup } = parts(root);
    root.cnTyped = false;
    if (isOpen(popup)) popup.hidePopover();
    input.setAttribute("aria-expanded", "false");
    input.removeAttribute("aria-activedescendant");
    sync(root);
  };

  const pick = (root, value) => {
    const { select } = parts(root);
    const changed = select.value !== value;
    select.value = value;
    root.cnPicked = value ? { value, text: select.selectedOptions[0].textContent } : null;
    close(root);
    if (!changed) return;
    for (const type of ["input", "change"]) select.dispatchEvent(new Event(type, { bubbles: true }));
  };

  const remember = (root) => {
    const { select } = parts(root);
    root.cnPicked = select.value ? { value: select.value, text: select.selectedOptions[0].textContent } : null;
  };

  const enhance = (root) => {
    const { select, input } = parts(root);
    const label = root.querySelector(".cn-label");
    root.querySelector(".cn-combobox-native").hidden = true;
    root.querySelector(".cn-combobox-box").hidden = false;
    label.htmlFor = input.id;
    for (const name of ["aria-describedby", "aria-invalid"]) {
      if (select.hasAttribute(name)) input.setAttribute(name, select.getAttribute(name));
    }
    // A hidden select cannot be pointed at by the browser's validation; the input can.
    input.required = select.required;
    select.required = false;
    root.setAttribute("data-cn-ready", "");
    remember(root);
    sync(root);
  };

  const scan = () => document.querySelectorAll('[data-ui="combobox"]:not([data-cn-ready])').forEach(enhance);
  scan();
  new MutationObserver((changes) => {
    scan();
    const touched = new Set();
    for (const { target } of changes) {
      // A morph rewrites an option's text or value in place.
      const element = target.nodeType === Node.TEXT_NODE ? target.parentElement : target;
      const select = element?.closest('[data-ui="combobox"] select');
      if (select) touched.add(select.closest('[data-ui="combobox"]'));
    }
    for (const root of touched) {
      sync(root);
      if (isOpen(parts(root).popup)) {
        build(root);
        place(root);
      }
    }
  }).observe(document.documentElement, {
    subtree: true,
    childList: true,
    characterData: true,
    attributes: true,
    attributeFilter: ["value", "label", "disabled", "data-cn-detail"],
  });

  const rootOf = (node) => node.closest?.('[data-ui="combobox"][data-cn-ready]');
  document.addEventListener("input", (event) => {
    if (!event.target.matches?.(".cn-combobox-input")) return;
    const root = rootOf(event.target);
    root.cnTyped = true;
    const { popup } = parts(root);
    if (!isOpen(popup)) open(root);
    else {
      build(root);
      place(root);
    }
  });
  document.addEventListener("keydown", (event) => {
    if (!event.target.matches?.(".cn-combobox-input") || event.isComposing) return;
    const root = rootOf(event.target);
    const { popup, list } = parts(root);
    const shown = isOpen(popup);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      if (!shown) open(root);
      else if (!event.altKey) {
        const usable = options(list).filter((item) => !item.hasAttribute("aria-disabled"));
        const at = usable.indexOf(active(list));
        const step = event.key === "ArrowDown" ? 1 : -1;
        activate(root, usable.at((at + step + usable.length) % usable.length));
      }
    } else if (event.key === "Enter" && shown) {
      const item = active(list);
      if (item) pick(root, item.dataset.cnValue);
    } else if (event.key === "Escape" && shown) close(root);
    else return;
    event.preventDefault();
  });
  document.addEventListener("focusin", (event) => {
    if (event.target.matches?.(".cn-combobox-input")) event.target.select();
  });
  document.addEventListener("focusout", (event) => {
    if (!event.target.matches?.(".cn-combobox-input")) return;
    const root = rootOf(event.target);
    const { select, input } = parts(root);
    // Emptying the box clears an optional choice.
    if (root.cnTyped && !input.value && !input.required && select.value) pick(root, "");
    else close(root);
  });
  // The focus stays in the input while the list is used.
  document.addEventListener("pointerdown", (event) => {
    if (event.target.closest?.(".cn-combobox-popup")) event.preventDefault();
  });
  document.addEventListener("click", (event) => {
    const item = event.target.closest?.(".cn-combobox-option");
    if (item) {
      if (!item.hasAttribute("aria-disabled")) pick(rootOf(item), item.dataset.cnValue);
    } else if (event.target.matches?.(".cn-combobox-input, .cn-combobox-box > .cn-icon")) {
      const root = rootOf(event.target);
      parts(root).input.focus();
      open(root);
    }
  });
  // A signal, or a reset, sets the select without an event of its own.
  const resync = () => queueMicrotask(() => {
    for (const root of document.querySelectorAll('[data-ui="combobox"][data-cn-ready]')) {
      remember(root);
      sync(root);
    }
  });
  document.addEventListener("datastar-signal-patch", resync);
  document.addEventListener("reset", () => setTimeout(resync));
  const follow = () => {
    for (const root of document.querySelectorAll('[data-ui="combobox"][data-cn-ready]')) {
      if (isOpen(parts(root).popup)) place(root);
    }
  };
  addEventListener("resize", follow);
  document.addEventListener("scroll", follow, true);
})();
