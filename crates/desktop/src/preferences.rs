use app_core::{Error, Settings};
use app_locale::Language;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::tray::TrayHandle;
use crate::{AppReader, autostart, bus};

const CHANGED: &str = "preferences-changed";

#[derive(Debug, Clone, Serialize)]
pub struct Preferences {
    #[serde(flatten)]
    settings: Settings,
    autostart: bool,
    active_language: Language,
}

pub fn current(app: &AppHandle) -> Result<Preferences, Error> {
    let settings = app.state::<AppReader>().settings()?;
    Ok(Preferences {
        settings,
        autostart: autostart::is_enabled(),
        active_language: Language::resolve(settings.language),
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
