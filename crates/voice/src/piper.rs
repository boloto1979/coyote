use std::path::PathBuf;
use std::time::Duration;

use app_core::{ListenError, Voice};
use app_process::{ProcessError, run};

const PROGRAM: &str = "venv/bin/piper";
const MODEL: &str = "pt_BR-faber-medium.onnx";
const TIMEOUT: Duration = Duration::from_secs(300);

pub struct PiperVoice {
    directory: PathBuf,
}

impl PiperVoice {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }
}

impl Voice for PiperVoice {
    async fn speak(&self, script: &str) -> Result<Vec<u8>, ListenError> {
        let model = self.directory.join(MODEL);
        if !model.is_file() {
            return Err(ListenError::VoiceMissing);
        }

        let line = script.split_whitespace().collect::<Vec<_>>().join(" ");
        let arguments = ["-m", &model.to_string_lossy(), "-f", "-"];
        let output = run(&self.directory.join(PROGRAM), &arguments, &line, TIMEOUT)
            .await
            .map_err(|error| match error {
                ProcessError::Missing => ListenError::VoiceMissing,
                other => ListenError::VoiceFailed(other.to_string()),
            })?;
        if !output.status.success() || output.stdout.is_empty() {
            return Err(ListenError::VoiceFailed(
                String::from_utf8_lossy(&output.stderr).into_owned(),
            ));
        }
        Ok(output.stdout)
    }
}
