// The calendar of a date range. The two date inputs keep the value; this draws them and sets
// them.
(() => {
  const ROOT = '[data-ui="date-range"]';
  const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
  const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
  // Days are ISO texts, which also sort as text, and dates in UTC, where each has 24 hours.
  const date = (iso) => new Date(`${iso}T00:00:00Z`);
  const text = (d) => d.toISOString().slice(0, 10);
  const move = (iso, days) => {
    const d = date(iso);
    d.setUTCDate(d.getUTCDate() + days);
    return text(d);
  };
  const turn = (iso, months) => {
    const d = date(iso);
    const day = d.getUTCDate();
    d.setUTCDate(1);
    d.setUTCMonth(d.getUTCMonth() + months);
    const last = new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + 1, 0)).getUTCDate();
    d.setUTCDate(Math.min(day, last));
    return text(d);
  };
  const first = (iso) => `${iso.slice(0, 7)}-01`;
  const name = (iso) => `${date(iso).getUTCDate()} ${MONTHS[date(iso).getUTCMonth()]} ${date(iso).getUTCFullYear()}`;
  const short = (iso, year) => `${date(iso).getUTCDate()} ${MONTHS[date(iso).getUTCMonth()].slice(0, 3)}${year ? ` ${date(iso).getUTCFullYear()}` : ""}`;
  const today = () => {
    const now = new Date();
    return text(new Date(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate())));
  };

  const parts = (root) => {
    const [from, to] = root.querySelectorAll(".cn-range-end > input");
    return { from, to, panel: root.querySelector(".cn-range-panel"), months: [...root.querySelectorAll(".cn-range-month")] };
  };
  const shown = (root) => parts(root).months.filter((month) => month.getClientRects().length).length || 1;
  const say = (root, what) => (root.querySelector("[role=status]").textContent = what);

  // What the button says, which period it is, and that the end is not before the start.
  const label = (root) => {
    const { from, to } = parts(root);
    const range = root.querySelector(".cn-range-trigger > span");
    const [a, b] = [from.value, to.value];
    let says = range.dataset.cnEmpty;
    if (a && b) says = a === b ? short(a, true) : `${short(a, a.slice(0, 4) !== b.slice(0, 4))} – ${short(b, true)}`;
    else if (a) says = `From ${short(a, true)}`;
    else if (b) says = `Until ${short(b, true)}`;
    range.textContent = says;
    range.classList.toggle("cn-range-none", !a && !b);
    to.setCustomValidity(a && b && b < a ? "The end is before the start." : "");
    for (const preset of root.querySelectorAll(".cn-range-preset")) {
      preset.setAttribute("aria-pressed", String(preset.dataset.cnFrom === a && preset.dataset.cnTo === b));
    }
  };

  // Marks the range, or the one that would come of picking `hover` as its end.
  const paint = (root, hover) => {
    const { from, to } = parts(root);
    const ends = root.cnStart ? [root.cnStart, hover ?? root.cnStart].sort() : [from.value || to.value, to.value || from.value];
    for (const day of root.querySelectorAll(".cn-range-day")) {
      const iso = day.dataset.cnDay;
      const inside = ends[0] && iso >= ends[0] && iso <= ends[1];
      const marks = [iso === ends[0] && "start", iso === ends[1] && "end"].filter(Boolean).join(" ");
      if (inside) day.parentElement.dataset.cnIn = marks || "middle";
      else delete day.parentElement.dataset.cnIn;
      day.setAttribute("aria-pressed", String(Boolean(marks)));
    }
  };

  const build = (root, focus) => {
    const { from, months } = parts(root);
    const low = root.cnMin;
    const high = root.cnMax;
    const make = (tag, props) => Object.assign(document.createElement(tag), props);
    months.forEach((holder, at) => {
      const start = turn(root.cnMonth, at);
      const month = start.slice(0, 7);
      const title = `${MONTHS[Number(month.slice(5)) - 1]} ${month.slice(0, 4)}`;
      const table = make("table", { className: "cn-range-grid" });
      table.createCaption().className = "cn-sr";
      table.caption.textContent = title;
      const head = table.createTHead().insertRow();
      for (const day of DAYS) head.append(Object.assign(make("th", { scope: "col", abbr: day }), { textContent: day.slice(0, 2) }));
      const body = table.createTBody();
      let row = body.insertRow();
      for (let blank = (date(start).getUTCDay() + 6) % 7; blank > 0; blank -= 1) row.insertCell();
      for (let iso = start; iso.startsWith(month); iso = move(iso, 1)) {
        if (row.cells.length === 7) row = body.insertRow();
        const day = make("button", { type: "button", className: "cn-range-day", tabIndex: iso === root.cnDay ? 0 : -1, textContent: String(Number(iso.slice(8))) });
        day.dataset.cnDay = iso;
        day.setAttribute("aria-label", name(iso));
        if (iso === today()) day.setAttribute("aria-current", "date");
        day.disabled = (low && iso < low) || (high && iso > high);
        row.insertCell().append(day);
      }
      // Six weeks always, so the panel keeps its height.
      while (body.rows.length < 6) body.insertRow().insertCell().style.height = "36px";
      const heading = make("p", { className: "cn-range-title", textContent: title });
      heading.setAttribute("aria-hidden", "true");
      holder.replaceChildren(heading, table);
    });
    const [back, on] = root.querySelectorAll("[data-cn-turn]");
    back.disabled = Boolean(low) && root.cnMonth <= low;
    on.disabled = Boolean(high) && turn(root.cnMonth, shown(root)) > high;
    paint(root);
    if (focus) root.querySelector(`[data-cn-day="${root.cnDay}"]`)?.focus();
  };

  // Moves the day the keyboard is on, within the limits, and turns the page to it.
  const go = (root, iso, focus) => {
    if (root.cnMin && iso < root.cnMin) iso = root.cnMin;
    if (root.cnMax && iso > root.cnMax) iso = root.cnMax;
    root.cnDay = iso;
    const count = shown(root);
    if (!root.cnMonth || iso < root.cnMonth) root.cnMonth = first(iso);
    else if (iso >= turn(root.cnMonth, count)) root.cnMonth = turn(first(iso), 1 - count);
    build(root, focus);
    if (root.cnStart) paint(root, iso);
  };

  const set = (root, a, b) => {
    const { from, to, panel } = parts(root);
    root.cnStart = null;
    from.value = a;
    to.value = b;
    label(root);
    say(root, "");
    if (panel.matches(":popover-open")) panel.hidePopover();
    for (const input of [from, to]) input.dispatchEvent(new Event("input", { bubbles: true }));
    to.dispatchEvent(new Event("change", { bubbles: true }));
  };

  document.addEventListener(
    "toggle",
    (event) => {
      if (!event.target.matches?.(".cn-range-panel") || event.newState !== "open") return;
      const root = event.target.closest(ROOT);
      const { from, to } = parts(root);
      root.cnMin = from.min;
      root.cnMax = from.max;
      root.cnStart = root.cnMonth = null;
      // With a range its start is in view; without one the months end with this one.
      const day = from.value || to.value || today();
      root.cnMonth = from.value || to.value ? first(day) : turn(first(root.cnMax && root.cnMax < day ? root.cnMax : day), 1 - shown(root));
      go(root, day, true);
    },
    true,
  );
  document.addEventListener("click", (event) => {
    const root = event.target.closest?.(ROOT);
    if (!root) return;
    const day = event.target.closest(".cn-range-day");
    const preset = event.target.closest(".cn-range-preset");
    const page = event.target.closest("[data-cn-turn]");
    if (preset) set(root, preset.dataset.cnFrom, preset.dataset.cnTo);
    else if (event.target.closest("[data-cn-clear]")) set(root, "", "");
    else if (page) {
      root.cnMonth = turn(root.cnMonth, Number(page.dataset.cnTurn));
      root.cnDay = root.cnMonth;
      if (root.cnMin && root.cnDay < root.cnMin) root.cnDay = root.cnMin;
      build(root);
      say(root, root.querySelector(".cn-range-title").textContent);
      if (page.disabled) root.querySelector("[data-cn-turn]:enabled")?.focus();
    } else if (day && root.cnStart) set(root, ...[root.cnStart, day.dataset.cnDay].sort());
    else if (day) {
      root.cnStart = root.cnDay = day.dataset.cnDay;
      paint(root);
      say(root, `From ${name(root.cnStart)}. Now pick the end.`);
    }
  });
  document.addEventListener("keydown", (event) => {
    const day = event.target.closest?.(".cn-range-day");
    if (!day || event.altKey || event.ctrlKey || event.metaKey) return;
    const iso = day.dataset.cnDay;
    const weekday = (date(iso).getUTCDay() + 6) % 7;
    const to = {
      ArrowLeft: () => move(iso, -1),
      ArrowRight: () => move(iso, 1),
      ArrowUp: () => move(iso, -7),
      ArrowDown: () => move(iso, 7),
      Home: () => move(iso, -weekday),
      End: () => move(iso, 6 - weekday),
      PageUp: () => turn(iso, -1),
      PageDown: () => turn(iso, 1),
    }[event.key]?.();
    if (!to) return;
    event.preventDefault();
    go(day.closest(ROOT), to, true);
  });
  document.addEventListener("pointerover", (event) => {
    const day = event.target.closest?.(".cn-range-day");
    const root = day?.closest(ROOT);
    if (root?.cnStart) paint(root, day.dataset.cnDay);
  });
  // A typed date.
  document.addEventListener("input", (event) => {
    if (!event.target.matches?.(".cn-range-end > input") || !event.isTrusted) return;
    const root = event.target.closest(ROOT);
    root.cnStart = null;
    label(root);
    if (event.target.value) go(root, event.target.value);
    else paint(root);
  });
  // A signal, or a reset, sets the inputs without an event of its own.
  const resync = () => setTimeout(() => document.querySelectorAll(ROOT).forEach(label));
  document.addEventListener("datastar-signal-patch", resync);
  document.addEventListener("reset", resync);
  // The browser cannot point at an input in a closed panel.
  document.addEventListener(
    "invalid",
    (event) => {
      const panel = event.target.closest?.(".cn-range-panel");
      if (panel && !panel.matches(":popover-open")) panel.showPopover({ source: panel.closest(ROOT).querySelector(".cn-range-trigger") });
    },
    true,
  );
})();
