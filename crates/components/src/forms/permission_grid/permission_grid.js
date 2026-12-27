// The first row ticks a whole column.
window.chadcn.tickAll('[data-ui="permission-grid"]', (root, all) => {
  const rows = [...root.querySelectorAll("tbody > tr:not(.cn-perm-all)")];
  const at = all?.closest("td").cellIndex;
  return rows.flatMap((row) => [...(all ? row.cells[at] : row).querySelectorAll("input")]);
});
