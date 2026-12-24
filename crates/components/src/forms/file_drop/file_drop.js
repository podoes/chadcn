// Shows the chosen files of a file drop and marks it while something is dragged over it.
// Choosing and dropping are the native input's.
(() => {
  const show = (input) => {
    const names = input.files.length > 1 ? `${input.files.length} files` : input.files[0]?.name ?? "";
    input.parentElement.querySelector(".cn-drop-chosen").textContent = names;
  };
  document.addEventListener("change", (event) => {
    if (event.target.matches?.(".cn-drop-input")) show(event.target);
  });
  document.addEventListener("reset", (event) => {
    setTimeout(() => event.target.querySelectorAll(".cn-drop-input").forEach(show));
  });
  for (const type of ["dragenter", "dragover", "dragleave", "drop"]) {
    document.addEventListener(type, (event) => {
      const box = event.target.closest?.(".cn-drop");
      if (!box || box.querySelector("input:disabled")) return;
      // `dragleave` also fires when the pointer moves between the box's own children.
      if (type === "dragleave" && box.contains(event.relatedTarget)) return;
      box.toggleAttribute("data-over", type === "dragenter" || type === "dragover");
    });
  }
})();
