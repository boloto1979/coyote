use std::collections::HashMap;
use std::sync::LazyLock;

use app_core::LanguageChoice;
use serde::Serialize;

type Texts = HashMap<String, String>;

static PORTUGUESE: LazyLock<Texts> =
    LazyLock::new(|| parse(include_str!("../../../locales/pt-BR.json")));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| parse(include_str!("../../../locales/en.json")));

const SYSTEM_VARIABLES: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Language {
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "en")]
    English,
}

impl Language {
    pub fn resolve(choice: LanguageChoice) -> Self {
        match choice {
            LanguageChoice::System => Self::of_system(),
            LanguageChoice::Portuguese => Self::Portuguese,
            LanguageChoice::English => Self::English,
        }
    }

    pub fn of_locale(locale: &str) -> Self {
        match locale.split(['_', '-', '.', '@']).next() {
            Some(code) if code.eq_ignore_ascii_case("pt") => Self::Portuguese,
            _ => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Portuguese => LanguageChoice::Portuguese,
            Self::English => LanguageChoice::English,
        }
        .as_str()
    }

    pub fn text(self, key: &str) -> &'static str {
        self.texts().get(key).map_or("", String::as_str)
    }

    pub fn count(self, key: &str, count: usize) -> String {
        let form = if count == 1 { "one" } else { "other" };
        self.text(&format!("{key}.{form}"))
            .replace("{count}", &count.to_string())
    }

    fn of_system() -> Self {
        SYSTEM_VARIABLES
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())
            .map_or(Self::English, |value| Self::of_locale(&value))
    }

    fn texts(self) -> &'static Texts {
        match self {
            Self::Portuguese => &PORTUGUESE,
            Self::English => &ENGLISH,
        }
    }
}

fn parse(source: &str) -> Texts {
    serde_json::from_str(source).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn languages_have_the_same_texts() {
        let keys = |texts: &'static Texts| texts.keys().collect::<BTreeSet<_>>();
        assert!(!PORTUGUESE.is_empty());
        assert_eq!(keys(&PORTUGUESE), keys(&ENGLISH));
        for (key, text) in PORTUGUESE.iter() {
            assert!(!text.is_empty() && !ENGLISH[key].is_empty(), "{key}");
            assert_eq!(placeholders(text), placeholders(&ENGLISH[key]), "{key}");
        }
    }

    #[test]
    fn unsupported_locales_use_english() {
        for locale in ["pt_BR.UTF-8", "pt-BR", "pt", "PT_br"] {
            assert_eq!(Language::of_locale(locale), Language::Portuguese);
        }
        for locale in ["en_US.UTF-8", "es_ES.UTF-8", "C", "C.UTF-8", "", "ptx"] {
            assert_eq!(Language::of_locale(locale), Language::English);
        }
    }

    #[test]
    fn counts_choose_the_right_form() {
        let key = "notification.news";
        assert_eq!(Language::Portuguese.count(key, 1), "1 novidade hoje");
        assert_eq!(Language::Portuguese.count(key, 8), "8 novidades hoje");
        assert_eq!(Language::English.count(key, 1), "1 new story today");
    }
}
