use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

use app_core::ListenError;
use app_process::{ProcessError, locate, run_in};
use serde_json::{Value, json};

use crate::assistant::Locations;
use crate::task::Task;

const PROGRAM: &str = "agy";
const MODEL: &str = "gemini-helium-low";
const AGENTS: &str = ".agents/agents";
const TIMEOUT: Duration = Duration::from_secs(180);
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(20);
const DENIED: [&str; 8] = [
    "command(*)",
    "unsandboxed(*)",
    "read_file(*)",
    "write_file(*)",
    "read_url(*)",
    "execute_url(*)",
    "download_url(*)",
    "mcp(*)",
];

#[derive(Clone)]
pub struct Antigravity {
    program: Option<PathBuf>,
    workspace: PathBuf,
    data: PathBuf,
}

impl Antigravity {
    pub fn installed(locations: &Locations) -> Self {
        Self {
            program: locate(PROGRAM, &locations.programs),
            workspace: locations.workspace.clone(),
            data: locations.antigravity_data.clone(),
        }
    }

    pub fn at(program: PathBuf, workspace: PathBuf, data: PathBuf) -> Self {
        Self {
            program: Some(program),
            workspace,
            data,
        }
    }

    pub fn is_installed(&self) -> bool {
        self.program.is_some()
    }

    pub(crate) async fn ask(&self, task: Task, input: &str) -> Result<String, ListenError> {
        let program = self.program.clone().ok_or(ListenError::NarratorMissing)?;
        self.write_agents()
            .map_err(|error| ListenError::NarratorFailed(error.to_string()))?;
        let request = json!({ "event": "user", "message": { "content": input } }).to_string();
        let antigravity = self.clone();
        tokio::spawn(async move { antigravity.converse(&program, task, &request).await })
            .await
            .map_err(|error| ListenError::NarratorFailed(error.to_string()))?
    }

    async fn converse(
        &self,
        program: &Path,
        task: Task,
        request: &str,
    ) -> Result<String, ListenError> {
        let settings = json!({
            "permissions": { "allow": [], "deny": DENIED },
            "toolPermission": "strict",
            "allowNonWorkspaceAccess": false,
        })
        .to_string();
        let arguments = [
            "--agent",
            task.name(),
            "--model",
            MODEL,
            "--settings",
            &settings,
            "--sandbox",
            "--disable-slash-commands",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
        ];
        let output = run_in(&self.workspace, program, &arguments, request, TIMEOUT)
            .await
            .map_err(|error| match error {
                ProcessError::Missing => ListenError::NarratorMissing,
                other => ListenError::NarratorFailed(other.to_string()),
            })?;
        let result = last_result(&output.stdout).ok_or_else(|| {
            ListenError::NarratorFailed(String::from_utf8_lossy(&output.stderr).into_owned())
        })?;
        if let Some(id) = result["conversation_id"].as_str().filter(|id| is_id(id)) {
            self.forget(program, id).await;
        }
        interpret(&result)
    }

    async fn forget(&self, program: &Path, id: &str) {
        let arguments = ["conversations", "clean", "--yes", id];
        if let Err(error) = run_in(&self.workspace, program, &arguments, "", CLEANUP_TIMEOUT).await
        {
            eprintln!("conversation not removed: {error}");
        }
        match fs::remove_dir_all(self.data.join("brain").join(id)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                eprintln!("conversation log not removed: {error}");
            }
            _ => {}
        }
    }

    fn write_agents(&self) -> io::Result<()> {
        let directory = self.workspace.join(AGENTS);
        for task in Task::ALL {
            let path = directory.join(format!("{}.md", task.name()));
            let content = agent(task);
            if fs::read_to_string(&path).is_ok_and(|current| current == content) {
                continue;
            }
            fs::create_dir_all(&directory)?;
            let partial = path.with_extension("partial");
            fs::write(&partial, content)?;
            fs::rename(partial, path)?;
        }
        Ok(())
    }
}

fn agent(task: Task) -> String {
    format!(
        "---\nname: {name}\ndescription: Answers with text only\ntools: []\nexcludeDefaultComponents: true\nsubagent: false\n---\n{prompt}",
        name = task.name(),
        prompt = task.prompt(),
    )
}

fn is_id(text: &str) -> bool {
    text.len() == 36
        && text
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
}

fn last_result(output: &[u8]) -> Option<Value> {
    String::from_utf8_lossy(output)
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|event| event["event"] == "result")
        .map(|mut event| event["result"].take())
}

fn interpret(result: &Value) -> Result<String, ListenError> {
    let response = result["response"].as_str().unwrap_or_default().trim();
    if result["status"] == "SUCCESS" && !response.is_empty() {
        return Ok(response.to_owned());
    }
    let error = result["error"].as_str().unwrap_or_default().to_owned();
    let reason = error.to_lowercase();
    let mentions = |words: &[&str]| words.iter().any(|word| reason.contains(word));
    Err(if mentions(&["authentication", "unauthenticated"]) {
        ListenError::NarratorLogin
    } else if mentions(&["quota", "resource_exhausted", "rate limit", "credits"]) {
        ListenError::NarratorLimit
    } else {
        ListenError::NarratorFailed(error)
    })
}
