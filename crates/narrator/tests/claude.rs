#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use app_core::{ListenError, Narrator};
use app_narrator::ClaudeNarrator;
use tempfile::TempDir;

fn program(directory: &TempDir, body: &str) -> PathBuf {
    let path = directory.path().join("claude");
    let source = path.with_extension("source");
    fs::write(&source, format!("#!/bin/sh\n{body}\n")).unwrap();
    let installed = Command::new("install")
        .args(["-m", "755"])
        .args([&source, &path])
        .status()
        .unwrap();
    assert!(installed.success());
    path
}

async fn answer(json: &str) -> Result<String, ListenError> {
    let directory = TempDir::new().unwrap();
    let path = program(&directory, &format!("cat > /dev/null\necho '{json}'"));
    ClaudeNarrator::at(path).script("t", "x").await
}

#[tokio::test]
async fn sends_article_by_stdin_without_tools() {
    let directory = TempDir::new().unwrap();
    let log = directory.path().join("log");
    let body = format!(
        "{{ for a in \"$@\"; do echo \"[$a]\"; done; cat; }} > {}\necho '{{\"is_error\":false,\"result\":\" ok \"}}'",
        log.display()
    );
    let narrator = ClaudeNarrator::at(program(&directory, &body));
    assert_eq!(narrator.script("Title", "Body").await.unwrap(), "ok");

    let log = fs::read_to_string(log).unwrap();
    assert!(log.contains("[--safe-mode]\n[--tools]\n[]\n[--strict-mcp-config]"));
    assert!(log.contains("Título: Title\n\nMatéria:\nBody"));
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
    assert_eq!(
        ClaudeNarrator::at("/missing/claude".into())
            .script("t", "x")
            .await,
        Err(ListenError::NarratorMissing)
    );
}
