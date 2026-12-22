import { api, subscribe, type Appearance } from "./api";

function apply({ dark, accent }: Appearance) {
  const root = document.documentElement;
  root.dataset.theme = dark ? "dark" : "light";
  if (!accent) return;
  const [red, green, blue] = accent;
  const luminance = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  root.style.setProperty("--accent", `rgb(${accent.map((c) => Math.round(c * 255)).join(" ")})`);
  root.style.setProperty("--on-accent", luminance > 0.5 ? "#000" : "#fff");
}

export function followSystemAppearance() {
  subscribe<Appearance>("appearance-changed", apply);
  void api.appearance().then(apply);
}
