use std::collections::HashMap;

use app_core::settings::MAX_VOLUME;
use app_core::{LanguageChoice, Settings, SettingsPatch, Theme};

const THEME: &str = "theme";
const LANGUAGE: &str = "language";
const NOTIFICATION: &str = "notification";
const SOUND: &str = "sound";
const VOLUME: &str = "volume";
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
    ]
    .into_iter()
    .flatten()
    .collect()
}
