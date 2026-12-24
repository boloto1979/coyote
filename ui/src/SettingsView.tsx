import { useCallback, useEffect, useState } from "react";
import { api, subscribe, type LanguageChoice, type Settings, type Theme, type VoiceSpeed } from "./api";
import { ASSISTANT_CHOICES, ASSISTANTS } from "./assistants";
import { IconButton } from "./IconButton";
import { ChoiceRow, Group, LinkRow, SliderRow, SwitchRow } from "./SettingsRows";
import { useLive } from "./useLive";
import { usePreferences, useText } from "./usePreferences";

const DAILY_LIMITS = [10, 20, 30];
const THEMES: Theme[] = ["system", "light", "dark"];
const VOICE_SPEEDS: VoiceSpeed[] = ["slow", "normal", "fast", "faster"];
const LANGUAGE_NAMES = { "pt-BR": "Português (Brasil)", en: "English" };

interface Props {
  onBack: () => void;
  onSites: () => void;
}

export function SettingsView({ onBack, onSites }: Props) {
  const { t, count, error } = useText();
  const preferences = usePreferences();
  const [problem, setProblem] = useState<unknown>(null);
  const report = useCallback((reason: unknown) => setProblem(reason), []);
  const sites = useLive(api.sites, report);

  useEffect(() => subscribe<string>("translation-failed", report), [report]);

  const update = (patch: Partial<Settings>) => {
    setProblem(null);
    void api.updateSettings(patch).catch(report);
  };

  const changeVolume = useCallback(
    (volume: number) => {
      setProblem(null);
      api.updateSettings({ volume }).then(api.previewSound).catch(report);
    },
    [report],
  );

  const changeAutostart = (enabled: boolean) => {
    setProblem(null);
    void api.setAutostart(enabled).catch(report);
  };

  const languages: { value: LanguageChoice; label: string }[] = [
    { value: "system", label: t("settings.language.system") },
    { value: "pt-BR", label: LANGUAGE_NAMES["pt-BR"] },
    { value: "en", label: LANGUAGE_NAMES.en },
  ];

  const assistants = ASSISTANT_CHOICES.map((value) => {
    const { name } = ASSISTANTS[value];
    const installed = preferences.installed_assistants.includes(value);
    return {
      value,
      label: installed ? name : t("settings.ai.missing", { name }),
      disabled: !installed,
    };
  });

  return (
    <>
      <header>
        <IconButton icon="back" label={t("settings.back")} onClick={onBack} />
        <h1>{t("settings.title")}</h1>
      </header>
      {problem !== null && (
        <p className="notice" role="status">
          {error(problem)}
        </p>
      )}
      <div className="list settings">
        <Group title={t("settings.group.news")}>
          <LinkRow
            label={t("settings.sites")}
            value={sites ? count("settings.sites_count", sites.length) : ""}
            onClick={onSites}
          />
          <ChoiceRow
            label={t("settings.limit")}
            value={String(preferences.daily_limit)}
            options={DAILY_LIMITS.map((limit) => ({
              value: String(limit),
              label: count("settings.limit_count", limit),
            }))}
            onChange={(limit) => update({ daily_limit: Number(limit) })}
          />
          <SwitchRow
            label={t("settings.translate")}
            detail={t("settings.uses_ai", { name: ASSISTANTS[preferences.assistant].name })}
            checked={preferences.translate_titles}
            onChange={(translate_titles) => update({ translate_titles })}
          />
        </Group>
        <Group title={t("settings.group.morning")}>
          <SwitchRow
            label={t("settings.notification")}
            checked={preferences.notification}
            onChange={(notification) => update({ notification })}
          />
          <SwitchRow
            label={t("settings.sound")}
            checked={preferences.sound}
            disabled={!preferences.notification}
            onChange={(sound) => update({ sound })}
          />
          <SliderRow
            label={t("settings.volume")}
            value={preferences.volume}
            disabled={!preferences.notification || !preferences.sound}
            onCommit={changeVolume}
          />
        </Group>
        <Group title={t("settings.group.listening")}>
          <ChoiceRow
            label={t("settings.voice_speed")}
            value={preferences.voice_speed}
            options={VOICE_SPEEDS.map((value) => ({
              value,
              label: t(`settings.voice_speed.${value}`),
            }))}
            onChange={(voice_speed) => update({ voice_speed })}
          />
          <ChoiceRow
            label={t("settings.ai")}
            value={preferences.assistant}
            options={assistants}
            onChange={(assistant) => update({ assistant })}
          />
        </Group>
        <Group title={t("settings.group.general")}>
          <ChoiceRow
            label={t("settings.theme")}
            value={preferences.theme}
            options={THEMES.map((value) => ({ value, label: t(`settings.theme.${value}`) }))}
            onChange={(theme) => update({ theme })}
          />
          <ChoiceRow
            label={t("settings.language")}
            value={preferences.language}
            options={languages}
            onChange={(language) => update({ language })}
          />
          <SwitchRow
            label={t("settings.autostart")}
            checked={preferences.autostart}
            onChange={changeAutostart}
          />
        </Group>
      </div>
    </>
  );
}
