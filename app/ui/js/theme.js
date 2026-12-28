// Light or dark. Runs before the first paint, so the window never flashes the other theme.
// The choice belongs to this computer's window, not to the CRM: "system", "light" or "dark".
(() => {
  const system = matchMedia("(prefers-color-scheme: dark)"), KEY = "theme";
  const read = () => { try { return localStorage.getItem(KEY) ?? "system"; } catch { return "system"; } };
  let choice = read();
  const paint = () => { document.documentElement.dataset.theme = choice === "system" ? (system.matches ? "dark" : "light") : choice; };
  system.addEventListener("change", paint);
  window.theme = {
    get: () => choice,
    set(next) {
      choice = ["light", "dark"].includes(next) ? next : "system";
      try { localStorage.setItem(KEY, choice); } catch { /* the choice then lasts until the window closes */ }
      paint();
    },
  };
  paint();
})();
