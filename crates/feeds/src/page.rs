use scraper::{ElementRef, Html, Selector};
use url::Url;

use crate::address::is_web;
use crate::http::Document;

pub struct Page {
    pub feeds: Vec<Url>,
    pub icon: Option<Url>,
}

pub fn inspect(document: &Document) -> Page {
    let html = Html::parse_document(&String::from_utf8_lossy(&document.body));
    let mut page = Page {
        feeds: Vec::new(),
        icon: None,
    };
    let Ok(links) = Selector::parse("link[rel][href]") else {
        return page;
    };

    for link in html.select(&links) {
        let Some(url) = target(&link, &document.url) else {
            continue;
        };
        if has_rel(&link, "alternate") && is_feed_type(&link) {
            page.feeds.push(url);
        } else if page.icon.is_none() && has_rel(&link, "icon") {
            page.icon = Some(url);
        }
    }
    page
}

fn target(link: &ElementRef<'_>, base: &Url) -> Option<Url> {
    base.join(link.attr("href")?).ok().filter(is_web)
}

fn has_rel(link: &ElementRef<'_>, expected: &str) -> bool {
    link.attr("rel").is_some_and(|rel| {
        rel.split_ascii_whitespace()
            .any(|value| value.eq_ignore_ascii_case(expected))
    })
}

fn is_feed_type(link: &ElementRef<'_>) -> bool {
    link.attr("type").is_some_and(|kind| {
        let kind = kind.trim().to_ascii_lowercase();
        kind.starts_with("application/rss+xml") || kind.starts_with("application/atom+xml")
    })
}
