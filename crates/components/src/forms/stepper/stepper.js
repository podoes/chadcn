// The minus and plus of a stepper; a typed number is moved into the range.
(() => {
  const ends = (input) => {
    const [less, more] = input.parentElement.querySelectorAll("[data-cn-step]");
    less.toggleAttribute("aria-disabled", false);
    more.toggleAttribute("aria-disabled", false);
    if (input.min !== "" && Number(input.value) <= Number(input.min)) less.setAttribute("aria-disabled", "true");
    if (input.max !== "" && Number(input.value) >= Number(input.max)) more.setAttribute("aria-disabled", "true");
  };
  document.addEventListener("click", (event) => {
    const button = event.target.closest?.("[data-cn-step]");
    if (!button || button.getAttribute("aria-disabled") === "true") return;
    const input = button.parentElement.querySelector("input");
    const before = input.value;
    button.dataset.cnStep > 0 ? input.stepUp() : input.stepDown();
    if (input.value === before) return;
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.dispatchEvent(new Event("change", { bubbles: true }));
    button.parentElement.querySelector("[role=status]").textContent = input.value;
  });
  document.addEventListener("input", (event) => {
    if (event.target.matches?.(".cn-stepper-input")) ends(event.target);
  });
  // Capturing, so the application's own listeners read the corrected number.
  document.addEventListener("change", (event) => {
    const input = event.target;
    if (!input.matches?.(".cn-stepper-input")) return;
    if (input.value === "") input.value = input.min || 0;
    else if (input.min !== "" && Number(input.value) < Number(input.min)) input.value = input.min;
    else if (input.max !== "" && Number(input.value) > Number(input.max)) input.value = input.max;
    ends(input);
  }, true);
  document.addEventListener("reset", (event) => {
    setTimeout(() => event.target.querySelectorAll(".cn-stepper-input").forEach(ends));
  });
})();
