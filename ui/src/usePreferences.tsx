import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { api, subscribe, type Appearance, type Preferences } from "./api";
import { textFor, type Text } from "./text";

interface Value {
  preferences: Preferences;
  text: Text;
}

const Context = createContext<Value | null>(null);

export function PreferencesProvider({ children }: { children: ReactNode }) {
  const [preferences, setPreferences] = useState<Preferences>();
  const [systemDark, setSystemDark] = useState(false);

  useEffect(() => {
    const stops = [
      subscribe<Preferences>("preferences-changed", setPreferences),
      subscribe<Appearance>("appearance-changed", ({ dark }) => setSystemDark(dark)),
    ];
    void Promise.all([api.appearance(), api.preferences()]).then(([{ dark }, loaded]) => {
      setSystemDark(dark);
      setPreferences(loaded);
    });
    return () => stops.forEach((stop) => stop());
  }, []);

  const value = useMemo(
    () => preferences && { preferences, text: textFor(preferences.active_language, preferences.assistant) },
    [preferences],
  );

  useEffect(() => {
    if (!value) return;
    const { theme, active_language } = value.preferences;
    const root = document.documentElement;
    root.lang = active_language;
    root.dataset.theme = theme === "system" ? (systemDark ? "dark" : "light") : theme;
    document.title = value.text.t("news.title");
  }, [value, systemDark]);

  return value ? <Context value={value}>{children}</Context> : null;
}

function useValue(): Value {
  const value = useContext(Context);
  if (!value) throw new Error("PreferencesProvider is missing");
  return value;
}

export const usePreferences = () => useValue().preferences;
export const useText = () => useValue().text;
