use std::path::PathBuf;
use std::time::Duration;

use app_core::{ListenError, Narrator, Translator};
use app_process::{ProcessError, locate, run};
use serde_json::{Value, json};

const PROGRAM: &str = "claude";
const MODEL: &str = "sonnet";
const SCRIPT_PROMPT: &str = include_str!("prompt.txt");
const TRANSLATION_PROMPT: &str = include_str!("translation.txt");
const TIMEOUT: Duration = Duration::from_secs(180);

pub struct Claude {
    program: Option<PathBuf>,
    directories: Vec<PathBuf>,
}

impl Claude {
    pub fn installed(directories: Vec<PathBuf>) -> Self {
        Self {
            program: None,
            directories,
        }
    }

    pub fn at(program: PathBuf) -> Self {
        Self {
            program: Some(program),
            directories: Vec::new(),
        }
    }

    async fn ask(&self, prompt: &str, input: &str) -> Result<String, ListenError> {
        let program = self
            .program
            .clone()
            .or_else(|| locate(PROGRAM, &self.directories))
            .ok_or(ListenError::NarratorMissing)?;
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
            prompt,
        ];
        let output =
            run(&program, &arguments, input, TIMEOUT)
                .await
                .map_err(|error| match error {
                    ProcessError::Missing => ListenError::NarratorMissing,
                    other => ListenError::NarratorFailed(other.to_string()),
                })?;
        interpret(&output.stdout)
    }
}

impl Narrator for Claude {
    async fn script(&self, text: &str) -> Result<String, ListenError> {
        self.ask(SCRIPT_PROMPT, text).await
    }
}

impl Translator for Claude {
    async fn translate(
        &self,
        titles: &[String],
        language: &str,
    ) -> Result<Vec<String>, ListenError> {
        let input = json!({ "language": language, "titles": titles }).to_string();
        let answer = self.ask(TRANSLATION_PROMPT, &input).await?;
        let list = answer
            .find('[')
            .zip(answer.rfind(']'))
            .and_then(|(start, end)| answer.get(start..=end))
            .unwrap_or_default();
        serde_json::from_str(list).map_err(|error| ListenError::NarratorFailed(error.to_string()))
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
