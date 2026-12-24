import { ASSISTANTS, type Assistant } from "./assistants";
import english from "../../locales/en.json";
import portuguese from "../../locales/pt-BR.json";

export type Language = "pt-BR" | "en";
export type TextKey = keyof typeof portuguese;
export type CountKey = TextKey extends infer Key ? (Key extends `${infer Base}.one` ? Base : never) : never;

const TEXTS: Record<Language, Record<TextKey, string>> = {
  "pt-BR": portuguese,
  en: english,
};

export interface Text {
  language: Language;
  t: (key: TextKey, values?: Record<string, string | number>) => string;
  count: (key: CountKey, count: number) => string;
  error: (error: unknown) => string;
  date: (value: string | null) => string;
}

export function textFor(language: Language, assistant: Assistant): Text {
  const texts = TEXTS[language];
  const { name, command } = ASSISTANTS[assistant];

  const t: Text["t"] = (key, values = {}) =>
    texts[key].replace(/\{(\w+)\}/g, (match, name: string) => String(values[name] ?? match));

  return {
    language,
    t,
    count: (key, count) => t(`${key}.${count === 1 ? "one" : "other"}` as TextKey, { count }),
    error: (error) => {
      const [code, status] = String(error).split(":");
      const key = `error.${code}`;
      return t(key in texts ? (key as TextKey) : "error.unknown", {
        status: status ?? "",
        name,
        command,
      });
    },
    date: (value) => {
      if (!value) return t("news.no_date");
      const date = new Date(value);
      const sameYear = date.getFullYear() === new Date().getFullYear();
      return new Intl.DateTimeFormat(language, {
        day: "numeric",
        month: "short",
        year: sameYear ? undefined : "numeric",
      }).format(date);
    },
  };
}
