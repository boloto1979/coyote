#![allow(clippy::unwrap_used)]

mod support;

use std::fs;

use app_core::{ListenError, Narrator, Translator};
use app_narrator::{Assistant, Claude};
use support::Fake;

fn claude(body: &str) -> Fake {
    Fake::new(body, |_, program| Assistant::Claude(Claude::at(program)))
}

async fn answer(json: &str) -> Result<String, ListenError> {
    let fake = claude(&format!("cat > /dev/null\necho '{json}'"));
    fake.assistant.script("x").await
}

#[tokio::test]
async fn sends_article_by_stdin_without_tools() {
    let fake = claude(
        "{ for a in \"$@\"; do echo \"[$a]\"; done; cat; } > \"$(dirname \"$0\")/log\"\necho '{\"is_error\":false,\"result\":\" ok \"}'",
    );
    assert_eq!(fake.assistant.script("Title\n\nBody").await.unwrap(), "ok");

    let log = fs::read_to_string(fake.path("log")).unwrap();
    assert!(log.contains("[--safe-mode]\n[--tools]\n[]\n[--strict-mcp-config]"));
    assert!(log.contains("Title\n\nBody"));
}

#[tokio::test]
async fn recognizes_each_failure() {
    assert_eq!(
        answer(r#"{"is_error":true,"api_error_status":null,"result":"Not logged in · Please run /login"}"#).await,
        Err(ListenError::NarratorLogin)
    );
    assert_eq!(
        answer(r#"{"is_error":true,"api_error_status":401,"result":"expired"}"#).await,
        Err(ListenError::NarratorLogin)
    );
    assert_eq!(
        answer(r#"{"is_error":true,"api_error_status":429,"result":"limit"}"#).await,
        Err(ListenError::NarratorLimit)
    );
    assert!(matches!(
        answer("broken").await,
        Err(ListenError::NarratorFailed(_))
    ));
    let missing = Assistant::Claude(Claude::at("/missing/claude".into()));
    assert_eq!(missing.script("x").await, Err(ListenError::NarratorMissing));
}

#[tokio::test]
async fn translates_titles_in_one_request() {
    let translate = async |json: &str| {
        let fake = claude(&format!("cat > /dev/null\ncat <<'END'\n{json}\nEND"));
        let titles = ["One".to_owned(), "Two".to_owned()];
        fake.assistant.translate(&titles, "pt-BR").await
    };
    let fenced = r#"{"is_error":false,"result":"```json\n[\"Um\",\"Dois\"]\n```"}"#;
    assert_eq!(translate(fenced).await.unwrap(), ["Um", "Dois"]);
    assert!(matches!(
        translate(r#"{"is_error":false,"result":"sorry"}"#).await,
        Err(ListenError::NarratorFailed(_))
    ));
}
