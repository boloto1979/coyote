mod address;
mod article;
mod http;
mod page;
mod parse;

use app_core::{FeedError, FeedSource, FetchedFeed};
use url::Url;

pub use article::WebArticles;
pub use http::Limits;

const COMMON_PATHS: &[&str] = &[
    "/feed",
    "/rss",
    "/rss.xml",
    "/atom.xml",
    "/feed.xml",
    "/index.xml",
];

pub struct WebFeeds {
    http: http::Http,
}

impl WebFeeds {
    pub fn new(limits: Limits) -> Result<Self, FeedError> {
        Ok(Self {
            http: http::Http::new(limits)?,
        })
    }

    async fn read_feed(&self, url: Url) -> Result<FetchedFeed, FeedError> {
        let document = self.http.get(url).await?;
        parse::feed(&document).ok_or(FeedError::NoFeed)
    }
}

impl FeedSource for WebFeeds {
    async fn discover(&self, address: &str) -> Result<FetchedFeed, FeedError> {
        let document = self.http.get(address::normalize(address)?).await?;
        if let Some(feed) = parse::feed(&document) {
            return Ok(feed);
        }

        let page = page::inspect(&document);
        let common = COMMON_PATHS
            .iter()
            .filter_map(|path| document.url.join(path).ok());
        for candidate in page.feeds.into_iter().chain(common) {
            if let Ok(mut feed) = self.read_feed(candidate).await {
                feed.site.icon_url = page.icon.map(String::from).or(feed.site.icon_url);
                return Ok(feed);
            }
        }
        Err(FeedError::NoFeed)
    }

    async fn fetch(&self, feed_url: &str) -> Result<FetchedFeed, FeedError> {
        self.read_feed(address::normalize(feed_url)?).await
    }
}
