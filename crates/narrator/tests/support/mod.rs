#![allow(clippy::unwrap_used, dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use app_narrator::Assistant;
use tempfile::TempDir;

pub struct Fake {
    pub directory: TempDir,
    pub assistant: Assistant,
}

impl Fake {
    pub fn new(body: &str, assistant: impl FnOnce(&Path, PathBuf) -> Assistant) -> Self {
        let directory = TempDir::new().unwrap();
        let source = directory.path().join("source");
        let program = directory.path().join("program");
        fs::write(&source, format!("#!/bin/sh\n{body}\n")).unwrap();
        let installed = Command::new("install")
            .args(["-m", "755"])
            .args([&source, &program])
            .status()
            .unwrap();
        assert!(installed.success());
        let assistant = assistant(directory.path(), program);
        Self {
            directory,
            assistant,
        }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.directory.path().join(name)
    }
}
