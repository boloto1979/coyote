use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::error::FeedError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Site {
    pub id: i64,
    pub name: String,
    pub feed_url: String,
    pub icon_url: Option<String>,
    pub last_error: Option<FeedError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSite {
    pub name: String,
    pub feed_url: String,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArticleState {
    New,
    Opened,
    Heard,
    Dismissed,
    Archived,
}

impl ArticleState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Opened => "opened",
            Self::Heard => "heard",
            Self::Dismissed => "dismissed",
            Self::Archived => "archived",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Article {
    pub id: i64,
    pub site_id: i64,
    pub site_name: String,
    pub site_icon_url: Option<String>,
    pub title: String,
    pub link: String,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewArticle {
    pub site_id: i64,
    pub entry: FeedEntry,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedEntry {
    pub key: String,
    pub title: String,
    pub link: String,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedFeed {
    pub site: NewSite,
    pub entries: Vec<FeedEntry>,
}
