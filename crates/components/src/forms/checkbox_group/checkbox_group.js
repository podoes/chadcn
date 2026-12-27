// The ticks for a section and for all, and the count.
window.chadcn.tickAll(
  '[data-ui="checkbox-group"]',
  (root, all) => (all?.closest(".cn-checks-part") ?? root).querySelectorAll(".cn-checks-options input"),
  (root, boxes) => {
    const says = root.querySelector(".cn-checks-count");
    const text = `${boxes.filter((box) => box.checked).length} of ${boxes.length} selected`;
    if (says && says.textContent !== text) says.textContent = text;
  },
);
