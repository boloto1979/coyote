use std::io;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;

use thiserror::Error;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum ProcessError {
    #[error("program not found")]
    Missing,
    #[error("timed out")]
    Timeout,
    #[error(transparent)]
    Io(io::Error),
}

pub async fn run(
    program: &Path,
    arguments: &[&str],
    input: &str,
    timeout: Duration,
) -> Result<Output, ProcessError> {
    run_in(&std::env::temp_dir(), program, arguments, input, timeout).await
}

pub async fn run_in(
    directory: &Path,
    program: &Path,
    arguments: &[&str],
    input: &str,
    timeout: Duration,
) -> Result<Output, ProcessError> {
    let mut child = Command::new(program)
        .args(arguments)
        .current_dir(directory)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => ProcessError::Missing,
            _ => ProcessError::Io(error),
        })?;
    let stdin = child.stdin.take();

    let write = async {
        if let Some(mut stdin) = stdin {
            let _ = stdin.write_all(input.as_bytes()).await;
        }
    };
    let finish = async { tokio::join!(write, child.wait_with_output()).1 };
    tokio::time::timeout(timeout, finish)
        .await
        .map_err(|_| ProcessError::Timeout)?
        .map_err(ProcessError::Io)
}

pub fn locate(name: &str, extra_directories: &[PathBuf]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(extra_directories.iter().cloned())
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
}
