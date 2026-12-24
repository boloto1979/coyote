#![allow(clippy::unwrap_used)]

mod support;

use std::fs;
use std::time::Duration;

use app_core::{ListenError, Narrator, Translator};
use app_narrator::{Antigravity, Assistant};
use support::Fake;

const ID: &str = "d2f0f8f7-a6cc-420c-a5af-c4a897401710";
const LOG: &str = "for a in \"$@\"; do echo \"[$a]\"; done >> ../log\ncat >> ../log";

fn antigravity(body: &str) -> Fake {
    Fake::new(body, |directory, program| {
        Assistant::Antigravity(Antigravity::at(
            program,
            directory.join("workspace"),
            directory.join("data"),
        ))
    })
}

fn success(response: &str) -> String {
    format!(
        "echo '{{\"event\":\"init\",\"conversation_id\":\"{ID}\"}}'\necho '{{\"event\":\"result\",\"result\":{{\"conversation_id\":\"{ID}\",\"status\":\"SUCCESS\",\"response\":\"{response}\"}}}}'"
    )
}

async fn failure(error: &str) -> ListenError {
    let result = format!(
        "{{\"event\":\"result\",\"result\":{{\"conversation_id\":\"\",\"status\":\"ERROR\",\"response\":\"\",\"error\":\"{error}\"}}}}"
    );
    let fake = antigravity(&format!("cat > /dev/null\necho '{result}'\nexit 1"));
    fake.assistant.script("x").await.unwrap_err()
}

#[tokio::test]
async fn reads_with_an_agent_that_has_no_tools() {
    let fake = antigravity(&format!("{LOG}\n{}", success(" ok ")));
    assert_eq!(
        fake.assistant.script("Title\n\n\"Body\"").await.unwrap(),
        "ok"
    );

    let log = fs::read_to_string(fake.path("log")).unwrap();
    assert!(log.contains("[--agent]\n[script]\n"));
    assert!(log.contains("[--sandbox]\n"));
    for denied in ["command(*)", "read_file(*)", "write_file(*)", "mcp(*)"] {
        assert!(log.contains(denied));
    }
    assert!(log.contains(r#""content":"Title\n\n\"Body\"""#));

    let agent = fs::read_to_string(fake.path("workspace/.agents/agents/script.md")).unwrap();
    assert!(agent.contains("\ntools: []\nexcludeDefaultComponents: true\n"));
}

#[tokio::test]
async fn leaves_no_trace_of_its_own_conversation() {
    let fake = antigravity(&format!("{LOG}\n{}", success("ok")));
    let own = fake.path("data/brain").join(ID);
    let other = fake.path("data/brain/another");
    fs::create_dir_all(own.join("logs")).unwrap();
    fs::create_dir_all(&other).unwrap();

    fake.assistant.script("x").await.unwrap();
    let log = fs::read_to_string(fake.path("log")).unwrap();
    assert!(log.contains(&format!("[conversations]\n[clean]\n[--yes]\n[{ID}]\n")));
    assert!(!own.exists());
    assert!(other.exists());
}

#[tokio::test]
async fn cancelled_reading_still_cleans_up() {
    let fake = antigravity(&format!("{LOG}\nsleep 0.3\n{}", success("ok")));
    let reading = tokio::time::timeout(Duration::from_millis(100), fake.assistant.script("x"));
    assert!(reading.await.is_err());

    let cleaned = async {
        while !fs::read_to_string(fake.path("log")).is_ok_and(|log| log.contains("[clean]")) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), cleaned)
        .await
        .unwrap();
}

#[tokio::test]
async fn recognizes_each_failure() {
    assert_eq!(
        failure("authentication failed or timed out").await,
        ListenError::NarratorLogin
    );
    assert_eq!(
        failure("You have exhausted your quota on this model.").await,
        ListenError::NarratorLimit
    );
    assert_eq!(
        failure("unknown agent").await,
        ListenError::NarratorFailed("unknown agent".into())
    );
    let silent = antigravity("cat > /dev/null\necho broken >&2\nexit 1");
    assert_eq!(
        silent.assistant.script("x").await,
        Err(ListenError::NarratorFailed("broken\n".into()))
    );
}

#[tokio::test]
async fn translates_titles_with_its_own_agent() {
    let answer = success(r#"[\"Um\"]"#);
    let fake = antigravity(&format!("{LOG}\n{answer}"));
    let titles = ["One".to_owned()];
    assert_eq!(
        fake.assistant.translate(&titles, "pt-BR").await.unwrap(),
        ["Um"]
    );
    let log = fs::read_to_string(fake.path("log")).unwrap();
    assert!(log.contains("[--agent]\n[headlines]\n"));
}
