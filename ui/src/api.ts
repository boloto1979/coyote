import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface Article {
  id: number;
  site_name: string;
  site_icon_url: string | null;
  title: string;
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
  accent: [number, number, number] | null;
}

export interface Listening {
  article_id: number;
  phase: "preparing" | "playing" | "paused";
  position: number;
  duration: number;
}

export interface ListeningFailure {
  article_id: number;
  code: string;
}

export interface Settings {
  sound: boolean;
  autostart: boolean;
}

export const api = {
  articles: () => invoke<Article[]>("articles"),
  dismiss: (id: number) => invoke<void>("dismiss", { id }),
  open: (id: number) => invoke<void>("open", { id }),
  refresh: () => invoke<void>("refresh"),
  sites: () => invoke<Site[]>("sites"),
  addSite: (address: string) => invoke<Site>("add_site", { address }),
  removeSite: (id: number) => invoke<void>("remove_site", { id }),
  appearance: () => invoke<Appearance>("appearance"),
  listening: () => invoke<Listening | null>("listening"),
  listen: (id: number) => invoke<void>("listen", { id }),
  togglePause: () => invoke<void>("toggle_pause"),
  stopListening: () => invoke<void>("stop_listening"),
  settings: () => invoke<Settings>("settings"),
  setSetting: (key: keyof Settings, enabled: boolean) => invoke<void>("set_setting", { key, enabled }),
  hide: () => invoke<void>("hide"),
};

export function subscribe<T>(event: string, handler: (payload: T) => void): () => void {
  const pending = listen<T>(event, ({ payload }) => handler(payload));
  return () => void pending.then((stop) => stop());
}
