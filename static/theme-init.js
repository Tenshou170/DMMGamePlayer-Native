// Pre-paint theme. The saved mode lives in the Rust settings file and arrives over an
// async command, so it is mirrored into localStorage to avoid a light-to-dark flash.
try {
  const mode = localStorage.getItem("dmm-theme") || "light";
  const dark =
    mode === "dark" ||
    (mode === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = mode;
  document.documentElement.style.colorScheme = dark ? "dark" : "light";
} catch {
  // The light palette in app.css remains the fallback when storage is unavailable.
}
