import { useEffect, useState } from "react";
import { api } from "./api";
import { NewsView } from "./NewsView";
import { SitesView } from "./SitesView";

export function App() {
  const [view, setView] = useState<"news" | "sites">("news");

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      if (view === "sites") setView("news");
      else void api.hide();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [view]);

  return (
    <main className="panel">
      {view === "news" ? (
        <NewsView onManageSites={() => setView("sites")} />
      ) : (
        <SitesView onBack={() => setView("news")} />
      )}
    </main>
  );
}
