#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::Command;

use app_core::{ListenError, Voice};
use app_voice::PiperVoice;
use tempfile::TempDir;

fn voice(body: &str) -> (TempDir, PiperVoice) {
    let directory = TempDir::new().unwrap();
    let programs = directory.path().join("venv/bin");
    fs::create_dir_all(&programs).unwrap();
    fs::write(directory.path().join("pt_BR-faber-medium.onnx"), "").unwrap();
    let program = programs.join("piper");
    let source = program.with_extension("source");
    fs::write(&source, format!("#!/bin/sh\n{body}\n")).unwrap();
    let installed = Command::new("install")
        .args(["-m", "755"])
        .args([&source, &program])
        .status()
        .unwrap();
    assert!(installed.success());
    let voice = PiperVoice::new(directory.path().to_owned());
    (directory, voice)
}

#[tokio::test]
async fn script_becomes_a_single_line() {
    let (_directory, voice) = voice("cat");
    assert_eq!(
        voice.speak("um\n\ndois  três").await.unwrap(),
        "um dois três".as_bytes()
    );
}

#[tokio::test]
async fn reports_missing_and_failing_voice() {
    let empty = TempDir::new().unwrap();
    assert_eq!(
        PiperVoice::new(empty.path().to_owned()).speak("oi").await,
        Err(ListenError::VoiceMissing)
    );
    let (_directory, voice) = voice("echo broken >&2; exit 1");
    assert_eq!(
        voice.speak("oi").await,
        Err(ListenError::VoiceFailed("broken\n".into()))
    );
}
