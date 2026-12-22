use serde::{Deserialize, Serialize};

pub const MAX_VOLUME: u8 = 100;
pub const DAILY_LIMITS: [u8; 3] = [10, 20, 30];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::System, Self::Light, Self::Dark]
            .into_iter()
            .find(|theme| theme.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LanguageChoice {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "en")]
    English,
}

impl LanguageChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Portuguese => "pt-BR",
            Self::English => "en",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::System, Self::Portuguese, Self::English]
            .into_iter()
            .find(|language| language.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Settings {
    pub theme: Theme,
    pub language: LanguageChoice,
    pub notification: bool,
    pub sound: bool,
    pub volume: u8,
    pub daily_limit: u8,
    pub translate_titles: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            language: LanguageChoice::default(),
            notification: true,
            sound: true,
            volume: 60,
            daily_limit: 20,
            translate_titles: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SettingsPatch {
    pub theme: Option<Theme>,
    pub language: Option<LanguageChoice>,
    pub notification: Option<bool>,
    pub sound: Option<bool>,
    pub volume: Option<u8>,
    pub daily_limit: Option<u8>,
    pub translate_titles: Option<bool>,
}
