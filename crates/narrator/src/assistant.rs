use std::path::PathBuf;

use app_core::{AssistantChoice, ListenError, Narrator, Translator};
use serde_json::json;

use crate::antigravity::Antigravity;
use crate::claude::Claude;
use crate::task::Task;

pub struct Locations {
    pub programs: Vec<PathBuf>,
    pub workspace: PathBuf,
    pub antigravity_data: PathBuf,
}

pub enum Assistant {
    Claude(Claude),
    Antigravity(Antigravity),
}

impl Assistant {
    pub fn installed(choice: AssistantChoice, locations: &Locations) -> Self {
        match choice {
            AssistantChoice::Claude => Self::Claude(Claude::installed(&locations.programs)),
            AssistantChoice::Antigravity => Self::Antigravity(Antigravity::installed(locations)),
        }
    }

    pub fn is_installed(&self) -> bool {
        match self {
            Self::Claude(claude) => claude.is_installed(),
            Self::Antigravity(antigravity) => antigravity.is_installed(),
        }
    }

    async fn ask(&self, task: Task, input: &str) -> Result<String, ListenError> {
        match self {
            Self::Claude(claude) => claude.ask(task, input).await,
            Self::Antigravity(antigravity) => antigravity.ask(task, input).await,
        }
    }
}

impl Narrator for Assistant {
    async fn script(&self, text: &str) -> Result<String, ListenError> {
        self.ask(Task::Script, text).await
    }
}

impl Translator for Assistant {
    async fn translate(
        &self,
        titles: &[String],
        language: &str,
    ) -> Result<Vec<String>, ListenError> {
        let input = json!({ "language": language, "titles": titles }).to_string();
        let answer = self.ask(Task::Headlines, &input).await?;
        let list = answer
            .find('[')
            .zip(answer.rfind(']'))
            .and_then(|(start, end)| answer.get(start..=end))
            .unwrap_or_default();
        serde_json::from_str(list).map_err(|error| ListenError::NarratorFailed(error.to_string()))
    }
}
