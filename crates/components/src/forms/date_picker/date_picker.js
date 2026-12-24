// Turns the months of a day picker and moves through its days with the arrow keys.
(() => {
  const show = (month) => {
    const calendar = month.parentElement;
    for (const other of calendar.querySelectorAll(".cn-cal-month")) other.toggleAttribute("data-cn-off", other !== month);
    calendar.querySelector("[role=status]").textContent = month.querySelector(".cn-cal-title").textContent;
  };
  document.addEventListener("click", (event) => {
    const button = event.target.closest?.("[data-cn-month]");
    if (!button) return;
    const month = button.closest(".cn-cal-month");
    const next = button.dataset.cnMonth > 0 ? month.nextElementSibling : month.previousElementSibling;
    show(next);
    // From the keyboard (no pointer click count), go on to a day: Tab would not reach the
    // days of a month while the picked one is in another.
    const day = next.querySelector("input:checked") ?? next.querySelector("input");
    if (event.detail === 0) day.focus();
    else {
      const same = next.querySelector(`[data-cn-month="${button.dataset.cnMonth}"]:enabled`);
      (same ?? next.querySelector("[data-cn-month]:enabled"))?.focus();
    }
  });
  const STEPS = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
  document.addEventListener("keydown", (event) => {
    const input = event.target;
    const step = STEPS[event.key];
    if (!step || !input.matches?.(".cn-day-input") || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    const date = new Date(`${input.value}T00:00:00Z`);
    date.setUTCDate(date.getUTCDate() + step);
    const wanted = date.toISOString().slice(0, 10);
    const days = [...input.closest(".cn-cal").querySelectorAll(".cn-day-input")];
    const next = step > 0 ? days.find((day) => day.value >= wanted) : days.findLast((day) => day.value <= wanted);
    if (!next) return;
    const month = next.closest(".cn-cal-month");
    if (month.hasAttribute("data-cn-off")) show(month);
    next.focus();
    next.checked = true;
    next.dispatchEvent(new Event("input", { bubbles: true }));
    next.dispatchEvent(new Event("change", { bubbles: true }));
  });
  // A required picker with nothing picked: the browser can only point at a shown day.
  document.addEventListener("invalid", (event) => {
    if (event.target.matches?.(".cn-day-input")) show(event.target.closest(".cn-cal-month"));
  }, true);
})();
