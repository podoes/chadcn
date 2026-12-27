// The combobox pattern for several choices over a native select: the input filters, the list
// and the tags are built from the select, and the select keeps the values.
(() => {
  const ROOT = '[data-ui="multi-select"]';
  const rootOf = (node) => node.closest?.(ROOT + "[data-cn-ready]");
  const parts = (root) => ({
    select: root.querySelector("select"),
    box: root.querySelector(".cn-multi-box"),
    input: root.querySelector(".cn-multi-input"),
    popup: root.querySelector(".cn-multi-popup"),
    list: root.querySelector("[role=listbox]"),
    status: root.querySelector("[role=status]"),
  });
  const isOpen = (popup) => popup.matches(":popover-open");
  const usable = (list) => [...list.querySelectorAll('[role="option"]:not([aria-disabled])')];
  const active = (list) => list.querySelector("[data-cn-active]");

  // The tags and the input say what the select has.
  const sync = (root) => {
    const { select, box, input } = parts(root);
    const chosen = [...select.selectedOptions];
    root.querySelector(".cn-multi-tags").replaceChildren(
      ...chosen.map((option) => {
        const tag = Object.assign(document.createElement("li"), { className: "cn-multi-tag" });
        const remove = Object.assign(document.createElement("button"), {
          type: "button",
          className: "cn-multi-remove",
          tabIndex: -1,
          disabled: select.disabled,
          value: option.value,
        });
        remove.setAttribute("aria-label", `Remove ${option.textContent}`);
        remove.append(box.querySelector("template").content.cloneNode(true));
        tag.append(Object.assign(document.createElement("span"), { textContent: option.textContent }), remove);
        return tag;
      }),
    );
    input.placeholder = chosen.length ? "" : root.cnPlaceholder;
    input.disabled = select.disabled;
    box.setAttribute("aria-disabled", String(select.disabled));
    input.setCustomValidity(root.cnRequired && !chosen.length ? "Choose at least one option." : "");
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
    const { box, popup } = parts(root);
    popup.style.width = `${box.offsetWidth}px`;
    window.chadcn.place(popup, box);
  };

  const build = (root) => {
    const { select, input, list } = parts(root);
    const was = active(list)?.dataset.cnValue;
    const query = input.value.trim().toLowerCase();
    const make = (tag, props) => Object.assign(document.createElement(tag), props);
    let at = 0;
    const row = (option, group) => {
      const detail = option.dataset.cnDetail ?? "";
      if (!`${option.textContent} ${detail} ${group}`.toLowerCase().includes(query)) return [];
      const item = make("div", { id: `${select.id}-option-${at++}`, className: "cn-multi-option" });
      item.setAttribute("role", "option");
      item.setAttribute("aria-selected", String(option.selected));
      if (option.disabled) item.setAttribute("aria-disabled", "true");
      item.dataset.cnValue = option.value;
      item.append(make("span", { textContent: option.textContent }));
      if (detail) item.append(make("small", { textContent: detail }));
      return [item];
    };
    const rows = [...select.children].flatMap((child) => {
      if (child.tagName !== "OPTGROUP") return row(child, "");
      const inside = [...child.children].flatMap((option) => row(option, child.label));
      if (!inside.length) return [];
      const group = make("div", {});
      group.setAttribute("role", "group");
      group.setAttribute("aria-label", child.label);
      const title = make("div", { className: "cn-multi-group", textContent: child.label });
      title.setAttribute("aria-hidden", "true");
      group.append(title, ...inside);
      return [group];
    });
    list.replaceChildren(...rows);
    root.querySelector(".cn-multi-empty").hidden = at > 0;
    const items = usable(list);
    activate(root, items.find((item) => item.dataset.cnValue === was) ?? items[0]);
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
    if (isOpen(popup)) popup.hidePopover();
    input.value = "";
    input.setAttribute("aria-expanded", "false");
    input.removeAttribute("aria-activedescendant");
  };

  const toggle = (root, value) => {
    const { select, input, popup, status } = parts(root);
    const option = [...select.options].find((o) => o.value === value);
    if (!option || option.disabled || select.disabled) return;
    option.selected = !option.selected;
    status.textContent = `${option.textContent} ${option.selected ? "added" : "removed"}`;
    input.value = "";
    sync(root);
    if (isOpen(popup)) {
      build(root);
      place(root);
    }
    for (const type of ["input", "change"]) select.dispatchEvent(new Event(type, { bubbles: true }));
  };

  const enhance = (root) => {
    const { select, box, input } = parts(root);
    root.cnPlaceholder = input.placeholder;
    // A hidden select cannot be pointed at by the browser's validation; the input can.
    root.cnRequired = select.required;
    select.required = false;
    select.hidden = true;
    box.hidden = false;
    root.querySelector(".cn-label").htmlFor = input.id;
    for (const name of ["aria-describedby", "aria-invalid"]) {
      if (select.hasAttribute(name)) input.setAttribute(name, select.getAttribute(name));
    }
    root.setAttribute("data-cn-ready", "");
    sync(root);
  };

  const scan = () => document.querySelectorAll(`${ROOT}:not([data-cn-ready])`).forEach(enhance);
  scan();
  // New fields, and options a server patched in.
  new MutationObserver((changes) => {
    scan();
    for (const root of new Set(changes.map((c) => c.target.closest?.("select") && rootOf(c.target)).filter(Boolean))) {
      sync(root);
      if (isOpen(parts(root).popup)) build(root);
    }
  }).observe(document.documentElement, { subtree: true, childList: true });

  document.addEventListener("input", (event) => {
    if (!event.target.matches?.(".cn-multi-input")) return;
    const root = rootOf(event.target);
    if (!isOpen(parts(root).popup)) return open(root);
    build(root);
    place(root);
  });
  document.addEventListener("keydown", (event) => {
    if (!event.target.matches?.(".cn-multi-input") || event.isComposing) return;
    const root = rootOf(event.target);
    const { select, input, popup, list } = parts(root);
    const shown = isOpen(popup);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      if (!shown) open(root);
      else {
        const items = usable(list);
        const step = event.key === "ArrowDown" ? 1 : -1;
        activate(root, items.at((items.indexOf(active(list)) + step + items.length) % items.length));
      }
    } else if (event.key === "Enter" && shown) {
      const item = active(list);
      if (item) toggle(root, item.dataset.cnValue);
    } else if (event.key === "Escape" && shown) close(root);
    else if (event.key === "Backspace" && !input.value && select.selectedOptions.length) {
      toggle(root, [...select.selectedOptions].at(-1).value);
    } else return;
    event.preventDefault();
  });
  document.addEventListener("focusout", (event) => {
    if (event.target.matches?.(".cn-multi-input")) close(rootOf(event.target));
  });
  // The focus stays in the input while the list and the tags are used.
  document.addEventListener("pointerdown", (event) => {
    if (event.target.closest?.(".cn-multi-popup, .cn-multi-box") && !event.target.matches(".cn-multi-input")) event.preventDefault();
  });
  document.addEventListener("click", (event) => {
    const root = rootOf(event.target);
    if (!root) return;
    const remove = event.target.closest(".cn-multi-remove");
    const item = event.target.closest(".cn-multi-option");
    if (remove) toggle(root, remove.value);
    else if (item) toggle(root, item.dataset.cnValue);
    else if (event.target.closest(".cn-multi-box")) {
      parts(root).input.focus();
      open(root);
    }
  });
  // A signal, or a reset, sets the select without an event of its own.
  const resync = () => setTimeout(() => document.querySelectorAll(`${ROOT}[data-cn-ready]`).forEach(sync));
  document.addEventListener("datastar-signal-patch", resync);
  document.addEventListener("reset", resync);
  const follow = () => {
    for (const popup of document.querySelectorAll(".cn-multi-popup:popover-open")) place(rootOf(popup));
  };
  addEventListener("resize", follow);
  document.addEventListener("scroll", follow, true);
})();
