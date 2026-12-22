#![allow(clippy::unwrap_used)]

use app_core::{ArticleSource, FeedError, ListenError};
use app_feeds::{Limits, WebArticles};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn read(status: u16, body: String) -> Result<String, ListenError> {
    let server = MockServer::start().await;
    Mock::given(path("/a"))
        .respond_with(ResponseTemplate::new(status).set_body_raw(body, "text/html"))
        .mount(&server)
        .await;
    WebArticles::new(Limits::default())
        .unwrap()
        .text(&format!("{}/a", server.uri()))
        .await
}

#[tokio::test]
async fn extracts_article_without_page_noise() {
    let paragraph = "The release fixes a serious problem, and users should update today. ";
    let html = format!(
        "<html><body><nav>Menu inicial</nav><article><h1>News</h1><p>{0}</p><p>{0}</p></article>
         <script>track()</script></body></html>",
        paragraph.repeat(6)
    );
    let text = read(200, html).await.unwrap();
    assert!(text.contains("serious problem"));
    assert!(!text.contains("track()"));
    assert!(!text.contains("Menu inicial"));
}

#[tokio::test]
async fn reports_blocked_empty_and_missing_pages() {
    assert_eq!(read(403, String::new()).await, Err(ListenError::Blocked));
    assert_eq!(
        read(200, "<html><body>Enable JavaScript</body></html>".into()).await,
        Err(ListenError::NoText)
    );
    assert_eq!(
        read(404, String::new()).await,
        Err(ListenError::Page(FeedError::Status(404)))
    );
}
