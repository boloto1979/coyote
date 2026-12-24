use std::future::Future;

use futures::{StreamExt, TryStreamExt, stream};
use thiserror::Error;

use crate::error::FeedError;
use crate::settings::VoiceSpeed;

const MAX_CHARACTERS: usize = 40_000;
const PART_BYTES: usize = 4_000;
const PARTS_AT_ONCE: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ListenError {
    #[error("site blocked reading")]
    Blocked,
    #[error("page has no readable text")]
    NoText,
    #[error("page unavailable: {0}")]
    Page(FeedError),
    #[error("AI program not found")]
    NarratorMissing,
    #[error("AI session missing or expired")]
    NarratorLogin,
    #[error("AI usage limit reached")]
    NarratorLimit,
    #[error("AI failed: {0}")]
    NarratorFailed(String),
    #[error("voice not installed")]
    VoiceMissing,
    #[error("voice failed: {0}")]
    VoiceFailed(String),
    #[error("audio playback failed: {0}")]
    Playback(String),
}

impl ListenError {
    pub fn affects_every_article(&self) -> bool {
        matches!(
            self,
            Self::NarratorMissing
                | Self::NarratorLogin
                | Self::NarratorLimit
                | Self::VoiceMissing
                | Self::Playback(_)
        )
    }

    pub fn is_lasting(&self) -> bool {
        match self {
            Self::Blocked | Self::NoText => true,
            Self::Page(error) => !error.is_connectivity(),
            _ => false,
        }
    }

    pub fn to_code(&self) -> String {
        match self {
            Self::Blocked => "blocked".into(),
            Self::NoText => "no_text".into(),
            Self::Page(error) => error.to_code(),
            Self::NarratorMissing => "narrator_missing".into(),
            Self::NarratorLogin => "narrator_login".into(),
            Self::NarratorLimit => "narrator_limit".into(),
            Self::NarratorFailed(_) => "narrator_failed".into(),
            Self::VoiceMissing => "voice_missing".into(),
            Self::VoiceFailed(_) => "voice_failed".into(),
            Self::Playback(_) => "playback_failed".into(),
        }
    }
}

pub trait ArticleSource: Send + Sync {
    fn text(&self, link: &str) -> impl Future<Output = Result<String, ListenError>> + Send;
}

pub trait Narrator: Send + Sync {
    fn script(&self, text: &str) -> impl Future<Output = Result<String, ListenError>> + Send;
}

pub trait Voice: Send + Sync {
    fn speak(
        &self,
        script: &str,
        speed: VoiceSpeed,
    ) -> impl Future<Output = Result<Vec<u8>, ListenError>> + Send;
}

pub struct Storyteller<A, N, V> {
    articles: A,
    narrator: N,
    voice: V,
}

impl<A: ArticleSource, N: Narrator, V: Voice> Storyteller<A, N, V> {
    pub fn new(articles: A, narrator: N, voice: V) -> Self {
        Self {
            articles,
            narrator,
            voice,
        }
    }

    pub async fn script(&self, title: &str, link: &str) -> Result<String, ListenError> {
        let mut text = self.articles.text(link).await?;
        if let Some((end, _)) = text.char_indices().nth(MAX_CHARACTERS) {
            text.truncate(end);
        }
        let parts = split(&format!("{title}\n\n{text}"));
        let scripts: Vec<String> = stream::iter(parts)
            .map(|part| async move { self.narrator.script(&part).await })
            .buffered(PARTS_AT_ONCE)
            .try_collect()
            .await?;
        Ok(scripts.join("\n\n"))
    }

    pub async fn speak(&self, script: &str, speed: VoiceSpeed) -> Result<Vec<u8>, ListenError> {
        self.voice.speak(script, speed).await
    }
}

fn split(text: &str) -> Vec<String> {
    let pieces = text.split_inclusive('\n').flat_map(|paragraph| {
        let separator = if paragraph.len() > PART_BYTES {
            ". "
        } else {
            "\n"
        };
        paragraph.split_inclusive(separator)
    });
    let mut parts = vec![String::new()];
    for piece in pieces {
        match parts.last_mut() {
            Some(part) if part.is_empty() || part.len() + piece.len() <= PART_BYTES => {
                part.push_str(piece);
            }
            _ => parts.push(piece.to_owned()),
        }
    }
    parts.retain(|part| !part.trim().is_empty());
    parts
}
