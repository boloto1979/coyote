import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Assistant } from "./assistants";
import type { Language } from "./text";

export interface Article {
  id: number;
  title: string;
  translation: string | null;
  published_at: string | null;
}

export interface Site {
  id: number;
  name: string;
  feed_url: string;
  icon_url: string | null;
  last_error: string | null;
}

export interface Appearance {
  dark: boolean;
}

export interface Place {
  current: number;
  total: number;
}

export interface Listening {
  article_id: number;
  phase: "preparing" | "playing" | "paused";
  position: number;
  duration: number;
  journal: Place | null;
}

export interface Bookmark {
  article_id: number;
  position: number;
  duration: number;
}

export interface ListeningFailure {
  article_id: number;
  code: string;
}

export type Theme = "system" | "light" | "dark";
export type VoiceSpeed = "slow" | "normal" | "fast" | "faster";
export type LanguageChoice = "system" | Language;

export interface Settings {
  theme: Theme;
  language: LanguageChoice;
  notification: boolean;
  sound: boolean;
  volume: number;
  daily_limit: number;
  translate_titles: boolean;
  voice_speed: VoiceSpeed;
  assistant: Assistant;
}

export interface Preferences extends Settings {
  autostart: boolean;
  active_language: Language;
  installed_assistants: Assistant[];
}

export const api = {
  articles: () => invoke<Article[]>("articles"),
  dismiss: (id: number) => invoke<void>("dismiss", { id }),
  restore: (id: number) => invoke<void>("restore", { id }),
  open: (id: number) => invoke<void>("open", { id }),
  refresh: () => invoke<void>("refresh"),
  sites: () => invoke<Site[]>("sites"),
  addSite: (address: string) => invoke<Site>("add_site", { address }),
  removeSite: (id: number) => invoke<void>("remove_site", { id }),
  appearance: () => invoke<Appearance>("appearance"),
  listening: () => invoke<Listening | null>("listening"),
  bookmarks: () => invoke<Bookmark[]>("bookmarks"),
  listen: (id: number, fromStart = false) => invoke<void>("listen", { id, fromStart }),
  listenAll: () => invoke<void>("listen_all"),
  skip: () => invoke<void>("skip"),
  togglePause: () => invoke<void>("toggle_pause"),
  stopListening: () => invoke<void>("stop_listening"),
  preferences: () => invoke<Preferences>("preferences"),
  updateSettings: (patch: Partial<Settings>) => invoke<void>("update_settings", { patch }),
  setAutostart: (enabled: boolean) => invoke<void>("set_autostart", { enabled }),
  previewSound: () => invoke<void>("preview_sound"),
  resize: (height: number) => invoke<void>("resize", { height }),
  hide: () => invoke<void>("hide"),
};

export function subscribe<T>(event: string, handler: (payload: T) => void): () => void {
  const pending = listen<T>(event, ({ payload }) => handler(payload));
  return () => void pending.then((stop) => stop());
}
