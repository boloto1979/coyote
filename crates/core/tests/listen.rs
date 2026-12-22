#![allow(clippy::unwrap_used)]

use app_core::{ArticleSource, ListenError, Narrator, Storyteller, Voice};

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
    async fn speak(&self, script: &str) -> Result<Vec<u8>, ListenError> {
        Ok(script.as_bytes().to_vec())
    }
}

#[tokio::test]
async fn long_text_is_cut_on_character_boundary() {
    let teller = Storyteller::new(Page(Ok("é".repeat(50_000))), Echo, Echo);
    let audio = String::from_utf8(teller.tell("t", "l").await.unwrap()).unwrap();
    assert_eq!(audio.matches('é').count(), 40_000);
}

#[tokio::test]
async fn blocked_page_stops_before_the_narrator() {
    let teller = Storyteller::new(Page(Err(ListenError::Blocked)), Echo, Echo);
    assert_eq!(teller.tell("t", "l").await, Err(ListenError::Blocked));
}

#[tokio::test]
async fn long_article_is_read_whole_and_in_order() {
    let paragraphs = (0..200).map(|index| format!("Paragraph {index}. {}", "word ".repeat(20)));
    let text = paragraphs.collect::<Vec<_>>().join("\n");
    let teller = Storyteller::new(Page(Ok(text.clone())), Echo, Echo);
    let audio = String::from_utf8(teller.tell("Title", "l").await.unwrap()).unwrap();
    assert!(audio.matches('<').count() > 1);
    let spoken = audio.replace(['<', '>'], "");
    assert!(
        spoken
            .split_whitespace()
            .eq(format!("Title {text}").split_whitespace())
    );
}
