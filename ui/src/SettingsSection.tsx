import { useEffect, useState } from "react";
import { api, type Settings } from "./api";

const LABELS: Record<keyof Settings, string> = {
  sound: "Som na notificação",
  autostart: "Iniciar com o PC",
};

export function SettingsSection({ onError }: { onError: (error: unknown) => void }) {
  const [settings, setSettings] = useState<Settings>();

  useEffect(() => {
    api.settings().then(setSettings, onError);
  }, [onError]);

  if (!settings) return null;

  const toggle = (key: keyof Settings, enabled: boolean) => {
    api
      .setSetting(key, enabled)
      .catch(onError)
      .then(api.settings)
      .then(setSettings, onError);
  };

  return (
    <section className="settings" aria-label="Ajustes">
      {(Object.keys(LABELS) as (keyof Settings)[]).map((key) => (
        <label key={key}>
          {LABELS[key]}
          <input
            type="checkbox"
            role="switch"
            checked={settings[key]}
            onChange={(event) => toggle(key, event.target.checked)}
          />
        </label>
      ))}
    </section>
  );
}
