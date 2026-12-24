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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssistantChoice {
    #[default]
    Claude,
    Antigravity,
}

impl AssistantChoice {
    pub const ALL: [Self; 2] = [Self::Claude, Self::Antigravity];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Antigravity => "antigravity",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|assistant| assistant.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
    Faster,
}

impl VoiceSpeed {
    pub const ALL: [Self; 4] = [Self::Slow, Self::Normal, Self::Fast, Self::Faster];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Normal => "normal",
            Self::Fast => "fast",
            Self::Faster => "faster",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|speed| speed.as_str() == value)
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
    pub voice_speed: VoiceSpeed,
    pub assistant: AssistantChoice,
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
            voice_speed: VoiceSpeed::default(),
            assistant: AssistantChoice::default(),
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
    pub voice_speed: Option<VoiceSpeed>,
    pub assistant: Option<AssistantChoice>,
}
