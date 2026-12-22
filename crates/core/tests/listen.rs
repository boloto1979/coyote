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
    async fn script(&self, title: &str, text: &str) -> Result<String, ListenError> {
        Ok(format!("{title}|{text}"))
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
    assert_eq!(audio.chars().count(), 40_002);
}

#[tokio::test]
async fn blocked_page_stops_before_the_narrator() {
    let teller = Storyteller::new(Page(Err(ListenError::Blocked)), Echo, Echo);
    assert_eq!(teller.tell("t", "l").await, Err(ListenError::Blocked));
}
