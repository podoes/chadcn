// Keeps a one time code to digits, also when it is pasted as "123 456".
(() => {
  const digits = (text) => text.replace(/\D/g, "");
  document.addEventListener("beforeinput", (event) => {
    const input = event.target;
    // Composition and autofill report no text here, and cannot be stopped.
    const text = event.data ?? event.dataTransfer?.getData("text/plain");
    if (!input.matches?.(".cn-otp-input") || !event.cancelable || !text || !/\D/.test(text)) return;
    event.preventDefault();
    const clean = digits(text).slice(0, input.maxLength - input.value.length + input.selectionEnd - input.selectionStart);
    if (!clean) return;
    input.setRangeText(clean, input.selectionStart, input.selectionEnd, "end");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
})();
