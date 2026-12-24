// Dismisses toasts, expires them, and keeps the region above an open modal.
(() => {
  const leave = (toast) => toast.remove();
  const arm = (toast) => {
    const ms = Number(toast.dataset.cnTimeout);
    if (!ms) return;
    let timer;
    const start = () => (timer = setTimeout(() => leave(toast), ms));
    const stop = () => clearTimeout(timer);
    toast.addEventListener("pointerenter", stop);
    toast.addEventListener("focusin", stop);
    toast.addEventListener("pointerleave", start);
    toast.addEventListener("focusout", start);
    start();
  };
  const armed = new WeakSet();
  const scan = () => {
    for (const toast of document.querySelectorAll(".cn-toast")) {
      if (armed.has(toast)) continue;
      armed.add(toast);
      arm(toast);
      // The top layer is ordered by when things opened: reopen to get above a dialog.
      const region = toast.closest(".cn-toasts");
      if (region?.showPopover) {
        region.popover = "manual";
        if (region.matches(":popover-open")) region.hidePopover();
        region.showPopover();
      }
    }
  };
  scan();
  new MutationObserver(scan).observe(document.documentElement, { childList: true, subtree: true });
  document.addEventListener("click", (event) => {
    const button = event.target.closest?.("[data-cn-dismiss]");
    if (button) leave(button.closest(".cn-toast"));
  });
})();
