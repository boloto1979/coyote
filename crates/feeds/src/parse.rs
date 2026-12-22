use app_core::{FeedEntry, FetchedFeed, NewSite};
use chrono::DateTime;
use feed_rs::model::{Entry, FeedType, Link, Text};
use scraper::Html;
use url::Url;

use crate::address::is_web;
use crate::http::Document;

pub fn feed(document: &Document) -> Option<FetchedFeed> {
    let feed = feed_rs::parser::parse(document.body.as_slice()).ok()?;
    if feed.feed_type == FeedType::JSON {
        return None;
    }

    let name = feed
        .title
        .as_ref()
        .map(plain_text)
        .filter(|title| !title.is_empty())
        .or_else(|| document.url.host_str().map(str::to_owned))?;
    let icon_url = document.url.join("/favicon.ico").ok().map(String::from);

    Some(FetchedFeed {
        site: NewSite {
            name,
            feed_url: document.url.to_string(),
            icon_url,
        },
        entries: feed
            .entries
            .into_iter()
            .filter_map(|item| entry(item, &document.url))
            .collect(),
    })
}

fn entry(item: Entry, base: &Url) -> Option<FeedEntry> {
    let link = article_link(&item.links, base)?;
    let title = item
        .title
        .as_ref()
        .map(plain_text)
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| link.to_string());
    let key = if item.id.is_empty() {
        link.to_string()
    } else {
        item.id
    };
    Some(FeedEntry {
        key,
        title,
        link: link.into(),
        published_at: item
            .published
            .or(item.updated)
            .and_then(|date| DateTime::from_timestamp(date.timestamp().as_second(), 0)),
    })
}

fn article_link(links: &[Link], base: &Url) -> Option<Url> {
    links
        .iter()
        .find(|link| matches!(link.rel.as_deref(), None | Some("alternate")))
        .or_else(|| links.first())
        .and_then(|link| base.join(&link.href).ok())
        .filter(is_web)
}

fn plain_text(text: &Text) -> String {
    let content = if text.content_type.subty() == "html" {
        Html::parse_fragment(&text.content)
            .root_element()
            .text()
            .collect()
    } else {
        text.content.clone()
    };
    content.split_whitespace().collect::<Vec<_>>().join(" ")
}
