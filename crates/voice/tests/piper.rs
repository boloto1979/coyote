#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::Command;

use app_core::{ListenError, Voice, VoiceSpeed};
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
        voice
            .speak("um\n\ndois  três", VoiceSpeed::Normal)
            .await
            .unwrap(),
        "um dois três".as_bytes()
    );
}

#[tokio::test]
async fn reports_missing_and_failing_voice() {
    let empty = TempDir::new().unwrap();
    assert_eq!(
        PiperVoice::new(empty.path().to_owned())
            .speak("oi", VoiceSpeed::Normal)
            .await,
        Err(ListenError::VoiceMissing)
    );
    let (_directory, voice) = voice("echo broken >&2; exit 1");
    assert_eq!(
        voice.speak("oi", VoiceSpeed::Normal).await,
        Err(ListenError::VoiceFailed("broken\n".into()))
    );
}

#[tokio::test]
async fn faster_speeds_shorten_the_speech() {
    let (_directory, voice) = voice("printf '%s' \"$6\"");
    let mut scales = Vec::new();
    for speed in VoiceSpeed::ALL {
        let output = voice.speak("oi", speed).await.unwrap();
        let scale: f64 = String::from_utf8(output).unwrap().parse().unwrap();
        scales.push(scale);
    }
    assert!((scales[1] - 1.0).abs() < f64::EPSILON);
    assert!(scales.is_sorted_by(|slower, faster| slower > faster));
}
