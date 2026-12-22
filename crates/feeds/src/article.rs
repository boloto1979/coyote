use app_core::{ArticleSource, FeedError, ListenError};
use dom_smoothie::{Config, Readability, TextMode};

use crate::address;
use crate::http::{Http, Limits};

const MIN_CHARACTERS: usize = 200;

pub struct WebArticles {
    http: Http,
}

impl WebArticles {
    pub fn new(limits: Limits) -> Result<Self, FeedError> {
        Ok(Self {
            http: Http::new(limits)?,
        })
    }
}

impl ArticleSource for WebArticles {
    async fn text(&self, link: &str) -> Result<String, ListenError> {
        let url = address::normalize(link).map_err(ListenError::Page)?;
        let document = self.http.get(url).await.map_err(unavailable)?;
        extract(&String::from_utf8_lossy(&document.body))
            .filter(|text| text.chars().count() >= MIN_CHARACTERS)
            .ok_or(ListenError::NoText)
    }
}

fn unavailable(error: FeedError) -> ListenError {
    match error {
        FeedError::Status(401 | 402 | 403 | 429 | 451) => ListenError::Blocked,
        other => ListenError::Page(other),
    }
}

fn extract(html: &str) -> Option<String> {
    let config = Config {
        text_mode: TextMode::Formatted,
        ..Default::default()
    };
    let article = Readability::new(html, None, Some(config))
        .ok()?
        .parse()
        .ok()?;
    Some(article.text_content.trim().to_owned())
}
