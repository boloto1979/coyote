#![allow(clippy::unwrap_used)]

use app_core::{ArticleSource, FeedError, ListenError, Narrator, Storyteller, Voice, VoiceSpeed};

struct Page(Result<String, ListenError>);
struct Echo;

impl ArticleSource for Page {
    async fn text(&self, _: &str) -> Result<String, ListenError> {
        self.0.clone()
    }
}

impl Narrator for Echo {
    async fn script(&self, text: &str) -> Result<String, ListenError> {
        Ok(format!("<{text}>"))
    }
}

impl Voice for Echo {
    async fn speak(&self, script: &str, _: VoiceSpeed) -> Result<Vec<u8>, ListenError> {
        Ok(script.as_bytes().to_vec())
    }
}

#[tokio::test]
async fn long_text_is_cut_on_character_boundary() {
    let teller = Storyteller::new(Page(Ok("é".repeat(50_000))), Echo);
    let script = teller.script(&Echo, "t", "l").await.unwrap();
    assert_eq!(script.matches('é').count(), 40_000);
}

#[test]
fn only_problems_of_the_page_itself_are_lasting() {
    let page = |error| ListenError::Page(error).is_lasting();
    assert!(ListenError::Blocked.is_lasting());
    assert!(ListenError::NoText.is_lasting());
    assert!(page(FeedError::Status(404)));
    assert!(!page(FeedError::Timeout));
    assert!(!page(FeedError::Unreachable));
    assert!(!ListenError::NarratorLimit.is_lasting());
}

#[tokio::test]
async fn blocked_page_stops_before_the_narrator() {
    let teller = Storyteller::new(Page(Err(ListenError::Blocked)), Echo);
    assert_eq!(
        teller.script(&Echo, "t", "l").await,
        Err(ListenError::Blocked)
    );
}

#[tokio::test]
async fn long_article_is_read_whole_and_in_order() {
    let paragraphs = (0..200).map(|index| format!("Paragraph {index}. {}", "word ".repeat(20)));
    let text = paragraphs.collect::<Vec<_>>().join("\n");
    let teller = Storyteller::new(Page(Ok(text.clone())), Echo);
    let script = teller.script(&Echo, "Title", "l").await.unwrap();
    assert!(script.matches('<').count() > 1);
    let spoken = script.replace(['<', '>'], "");
    assert!(
        spoken
            .split_whitespace()
            .eq(format!("Title {text}").split_whitespace())
    );
}
