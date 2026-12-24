use serde::{Serialize, Serializer};
use thiserror::Error;

use crate::listen::ListenError;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FeedError {
    #[error("invalid address")]
    InvalidAddress,
    #[error("no RSS or Atom feed found")]
    NoFeed,
    #[error("unreachable")]
    Unreachable,
    #[error("timed out")]
    Timeout,
    #[error("response too large")]
    TooLarge,
    #[error("HTTP status {0}")]
    Status(u16),
}

impl FeedError {
    pub fn is_connectivity(&self) -> bool {
        matches!(self, Self::Unreachable | Self::Timeout)
    }

    pub fn to_code(&self) -> String {
        match self {
            Self::InvalidAddress => "invalid_address".into(),
            Self::NoFeed => "no_feed".into(),
            Self::Unreachable => "unreachable".into(),
            Self::Timeout => "timeout".into(),
            Self::TooLarge => "too_large".into(),
            Self::Status(status) => format!("status:{status}"),
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "invalid_address" => Some(Self::InvalidAddress),
            "no_feed" => Some(Self::NoFeed),
            "unreachable" => Some(Self::Unreachable),
            "timeout" => Some(Self::Timeout),
            "too_large" => Some(Self::TooLarge),
            other => other
                .strip_prefix("status:")?
                .parse()
                .ok()
                .map(Self::Status),
        }
    }
}

impl Serialize for FeedError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_code())
    }
}

#[derive(Debug, Error)]
#[error("storage failure: {0}")]
pub struct StoreError(#[from] pub Box<dyn std::error::Error + Send + Sync>);

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Feed(#[from] FeedError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Assistant(#[from] ListenError),
    #[error("site already added")]
    DuplicateSite,
    #[error("not found")]
    NotFound,
}

impl Error {
    pub fn affects_every_article(&self) -> bool {
        match self {
            Self::Store(_) => true,
            Self::Assistant(error) => error.affects_every_article(),
            Self::Feed(_) | Self::DuplicateSite | Self::NotFound => false,
        }
    }

    pub fn to_code(&self) -> String {
        match self {
            Self::Feed(error) => error.to_code(),
            Self::Assistant(error) => error.to_code(),
            Self::Store(_) => "storage".into(),
            Self::DuplicateSite => "duplicate_site".into(),
            Self::NotFound => "not_found".into(),
        }
    }
}
