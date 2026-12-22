#![allow(clippy::unwrap_used)]

use std::time::Duration;

use app_core::{FeedError, FeedSource};
use app_feeds::{Limits, WebFeeds};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const RSS: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel>
<title>Blog</title><link>https://example.com</link>
<item><title>A &amp; B &lt;template&gt;</title><link>https://example.com/1</link><guid>g1</guid>
<pubDate>Tue, 22 Dec 2026 10:00:00 GMT</pubDate></item>
<item><title>Bad</title><link>javascript:alert(1)</link><guid>g2</guid></item>
<item><title>Relative</title><link>/3</link><guid>g3</guid></item>
</channel></rss>"#;

const ATOM: &str = r#"<?xml version="1.0"?><feed xmlns="http://www.w3.org/2005/Atom">
<title>Atom</title><id>a</id><updated>2026-12-22T10:00:00Z</updated>
<entry><id>e1</id><title type="html">&lt;b&gt;Bold&lt;/b&gt; title</title>
<link href="https://example.com/e1"/><updated>2026-12-22T10:00:00Z</updated></entry></feed>"#;

async fn serve(server: &MockServer, route: &str, body: &str, kind: &str) {
    Mock::given(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body.to_owned(), kind))
        .mount(server)
        .await;
}

fn feeds() -> WebFeeds {
    WebFeeds::new(Limits {
        timeout: Duration::from_millis(500),
        max_bytes: 4096,
    })
    .unwrap()
}

#[tokio::test]
async fn discovers_feed_declared_in_page() {
    let server = MockServer::start().await;
    let html = r#"<html><head><link rel="shortcut icon" href="/i.png">
        <link rel="alternate" type="application/rss+xml" href="news"></head></html>"#;
    serve(&server, "/", html, "text/html").await;
    serve(&server, "/news", RSS, "application/rss+xml").await;

    let feed = feeds().discover(&server.uri()).await.unwrap();
    assert_eq!(feed.site.name, "Blog");
    assert_eq!(feed.site.feed_url, format!("{}/news", server.uri()));
    assert_eq!(feed.site.icon_url, Some(format!("{}/i.png", server.uri())));
}

#[tokio::test]
async fn discovers_feed_in_common_path() {
    let server = MockServer::start().await;
    serve(&server, "/", "<html></html>", "text/html").await;
    serve(&server, "/atom.xml", ATOM, "application/atom+xml").await;

    let feed = feeds().discover(&server.uri()).await.unwrap();
    assert_eq!(feed.entries[0].title, "Bold title");
}

#[tokio::test]
async fn keeps_titles_as_text_and_only_web_links() {
    let server = MockServer::start().await;
    serve(&server, "/rss", RSS, "application/rss+xml").await;

    let feed = feeds()
        .fetch(&format!("{}/rss", server.uri()))
        .await
        .unwrap();
    assert_eq!(feed.entries.len(), 2);
    assert_eq!(feed.entries[0].title, "A & B <template>");
    assert_eq!(feed.entries[0].key, "g1");
    assert!(feed.entries[0].published_at.is_some());
    assert_eq!(feed.entries[1].link, format!("{}/3", server.uri()));
}

#[tokio::test]
async fn reports_each_failure() {
    let server = MockServer::start().await;
    serve(&server, "/plain", "<html></html>", "text/html").await;
    serve(&server, "/big", &"x".repeat(5000), "text/html").await;
    Mock::given(path("/slow"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(2)))
        .mount(&server)
        .await;
    let feeds = feeds();
    let url = |route: &str| format!("{}{route}", server.uri());

    let cases = [
        ("ftp://example.com".to_owned(), FeedError::InvalidAddress),
        ("".to_owned(), FeedError::InvalidAddress),
        (url("/plain"), FeedError::NoFeed),
        (url("/big"), FeedError::TooLarge),
        (url("/slow"), FeedError::Timeout),
        (url("/missing"), FeedError::Status(404)),
        ("http://127.0.0.1:1".to_owned(), FeedError::Unreachable),
    ];
    for (address, expected) in cases {
        assert_eq!(feeds.discover(&address).await.unwrap_err(), expected);
    }
}
