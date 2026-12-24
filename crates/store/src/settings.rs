use std::collections::HashMap;

use app_core::settings::{DAILY_LIMITS, MAX_VOLUME};
use app_core::{AssistantChoice, LanguageChoice, Settings, SettingsPatch, Theme, VoiceSpeed};

const THEME: &str = "theme";
const LANGUAGE: &str = "language";
const NOTIFICATION: &str = "notification";
const SOUND: &str = "sound";
const VOLUME: &str = "volume";
const DAILY_LIMIT: &str = "daily_limit";
const TRANSLATE_TITLES: &str = "translate_titles";
const VOICE_SPEED: &str = "voice_speed";
const ASSISTANT: &str = "assistant";
const ON: &str = "on";
const OFF: &str = "off";

pub fn read(values: &HashMap<String, String>) -> Settings {
    let value = |key: &str| values.get(key).map(String::as_str);
    let defaults = Settings::default();
    Settings {
        theme: value(THEME).and_then(Theme::parse).unwrap_or_default(),
        language: value(LANGUAGE)
            .and_then(LanguageChoice::parse)
            .unwrap_or_default(),
        notification: value(NOTIFICATION).map_or(defaults.notification, |value| value != OFF),
        sound: value(SOUND).map_or(defaults.sound, |value| value != OFF),
        volume: value(VOLUME)
            .and_then(|value| value.parse().ok())
            .map_or(defaults.volume, |volume: u8| volume.min(MAX_VOLUME)),
        daily_limit: value(DAILY_LIMIT)
            .and_then(|value| value.parse().ok())
            .filter(|limit| DAILY_LIMITS.contains(limit))
            .unwrap_or(defaults.daily_limit),
        translate_titles: value(TRANSLATE_TITLES)
            .map_or(defaults.translate_titles, |value| value == ON),
        voice_speed: value(VOICE_SPEED)
            .and_then(VoiceSpeed::parse)
            .unwrap_or_default(),
        assistant: value(ASSISTANT)
            .and_then(AssistantChoice::parse)
            .unwrap_or_default(),
    }
}

pub fn changes(patch: &SettingsPatch) -> Vec<(&'static str, String)> {
    let switch = |enabled: bool| if enabled { ON } else { OFF }.to_owned();
    [
        patch.theme.map(|theme| (THEME, theme.as_str().to_owned())),
        patch
            .language
            .map(|language| (LANGUAGE, language.as_str().to_owned())),
        patch
            .notification
            .map(|enabled| (NOTIFICATION, switch(enabled))),
        patch.sound.map(|enabled| (SOUND, switch(enabled))),
        patch
            .volume
            .map(|volume| (VOLUME, volume.min(MAX_VOLUME).to_string())),
        patch
            .daily_limit
            .filter(|limit| DAILY_LIMITS.contains(limit))
            .map(|limit| (DAILY_LIMIT, limit.to_string())),
        patch
            .translate_titles
            .map(|enabled| (TRANSLATE_TITLES, switch(enabled))),
        patch
            .voice_speed
            .map(|speed| (VOICE_SPEED, speed.as_str().to_owned())),
        patch
            .assistant
            .map(|assistant| (ASSISTANT, assistant.as_str().to_owned())),
    ]
    .into_iter()
    .flatten()
    .collect()
}
