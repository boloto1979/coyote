use std::path::PathBuf;
use std::time::Duration;

use app_core::ListenError;
use app_process::{ProcessError, locate, run};
use serde_json::Value;

use crate::task::Task;

const PROGRAM: &str = "claude";
const MODEL: &str = "sonnet";
const TIMEOUT: Duration = Duration::from_secs(180);

pub struct Claude {
    program: Option<PathBuf>,
}

impl Claude {
    pub fn installed(directories: &[PathBuf]) -> Self {
        Self {
            program: locate(PROGRAM, directories),
        }
    }

    pub fn at(program: PathBuf) -> Self {
        Self {
            program: Some(program),
        }
    }

    pub fn is_installed(&self) -> bool {
        self.program.is_some()
    }

    pub(crate) async fn ask(&self, task: Task, input: &str) -> Result<String, ListenError> {
        let program = self.program.as_ref().ok_or(ListenError::NarratorMissing)?;
        let arguments = [
            "-p",
            "--safe-mode",
            "--tools",
            "",
            "--strict-mcp-config",
            "--no-session-persistence",
            "--output-format",
            "json",
            "--model",
            MODEL,
            "--system-prompt",
            task.prompt(),
        ];
        let output =
            run(program, &arguments, input, TIMEOUT)
                .await
                .map_err(|error| match error {
                    ProcessError::Missing => ListenError::NarratorMissing,
                    other => ListenError::NarratorFailed(other.to_string()),
                })?;
        interpret(&output.stdout)
    }
}

fn interpret(output: &[u8]) -> Result<String, ListenError> {
    let response: Value = serde_json::from_slice(output)
        .map_err(|error| ListenError::NarratorFailed(error.to_string()))?;
    let result = response["result"].as_str().unwrap_or_default().trim();
    if response["is_error"].as_bool() == Some(false) && !result.is_empty() {
        return Ok(result.to_owned());
    }
    Err(match response["api_error_status"].as_u64() {
        Some(401) => ListenError::NarratorLogin,
        Some(429) => ListenError::NarratorLimit,
        _ if result.contains("/login") => ListenError::NarratorLogin,
        _ => ListenError::NarratorFailed(result.to_owned()),
    })
}
