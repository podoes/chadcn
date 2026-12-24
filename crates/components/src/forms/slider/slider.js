// Keeps a slider's fill and shown value next to its thumb.
(() => {
  const draw = (input) => {
    const low = Number(input.min);
    const span = Number(input.max) - low;
    input.style.setProperty("--cn-slider-at", span > 0 ? (input.value - low) / span : 0);
    const output = input.parentElement.querySelector("output");
    const text = output.dataset.unit ? `${input.value} ${output.dataset.unit}` : input.value;
    output.textContent = text;
    input.setAttribute("aria-valuetext", text);
  };
  document.addEventListener("input", (event) => {
    if (event.target.matches?.(".cn-slider-input")) draw(event.target);
  });
  // A reset changes the value without an input event, after this listener ran.
  document.addEventListener("reset", (event) => {
    setTimeout(() => event.target.querySelectorAll(".cn-slider-input").forEach(draw));
  });
})();
