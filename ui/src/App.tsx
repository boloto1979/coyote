import { useEffect, useState } from "react";
import { api } from "./api";
import { NewsView } from "./NewsView";
import { SettingsView } from "./SettingsView";
import { SitesView } from "./SitesView";

type View = "news" | "settings" | "sites";

const PARENT: Record<View, View | null> = {
  news: null,
  settings: "news",
  sites: "settings",
};

export function App() {
  const [view, setView] = useState<View>("news");

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      const parent = PARENT[view];
      if (parent) setView(parent);
      else void api.hide();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [view]);

  return (
    <main className="panel">
      {view === "news" && (
        <NewsView onSettings={() => setView("settings")} onSites={() => setView("sites")} />
      )}
      {view === "settings" && (
        <SettingsView onBack={() => setView("news")} onSites={() => setView("sites")} />
      )}
      {view === "sites" && <SitesView onBack={() => setView("settings")} />}
    </main>
  );
}
