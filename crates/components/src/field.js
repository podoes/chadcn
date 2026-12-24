// Shows or hides the password before a reveal button.
document.addEventListener("click", (event) => {
  const button = event.target.closest?.("[data-cn-reveal]");
  if (!button) return;
  const input = button.previousElementSibling;
  const show = input.type === "password";
  input.type = show ? "text" : "password";
  button.setAttribute("aria-pressed", String(show));
  button.setAttribute("aria-label", show ? "Hide password" : "Show password");
});
