use app_core::{AssistantChoice, Error, Settings};
use app_locale::Language;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::tray::TrayHandle;
use crate::{AppReader, assistant, autostart, bus};

const CHANGED: &str = "preferences-changed";

#[derive(Debug, Clone, Serialize)]
pub struct Preferences {
    #[serde(flatten)]
    settings: Settings,
    autostart: bool,
    active_language: Language,
    installed_assistants: Vec<AssistantChoice>,
}

pub fn current(app: &AppHandle) -> Result<Preferences, Error> {
    let settings = app.state::<AppReader>().settings()?;
    Ok(Preferences {
        settings,
        autostart: autostart::is_enabled(),
        active_language: Language::resolve(settings.language),
        installed_assistants: assistant::installed(),
    })
}

pub async fn changed(app: &AppHandle) -> Result<(), Error> {
    let preferences = current(app)?;
    if let Some(tray) = app.try_state::<TrayHandle>() {
        tray.set_language(preferences.active_language).await;
    }
    bus::status_changed(app).await?;
    if let Err(error) = app.emit(CHANGED, preferences) {
        eprintln!("event not delivered: {error}");
    }
    Ok(())
}
