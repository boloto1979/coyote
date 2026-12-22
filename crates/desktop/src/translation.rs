use app_core::Error;
use app_locale::Language;
use app_narrator::Claude;
use tauri::{AppHandle, Emitter, Manager};

use crate::{AppReader, assistant, news};

const FAILED: &str = "translation-failed";

pub struct Translation(Claude);

impl Default for Translation {
    fn default() -> Self {
        Self(assistant::installed())
    }
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = translate(&app).await {
            eprintln!("titles not translated: {error}");
            if let Err(error) = app.emit(FAILED, error.to_code()) {
                eprintln!("event not delivered: {error}");
            }
        }
    });
}

async fn translate(app: &AppHandle) -> Result<(), Error> {
    let reader = app.state::<AppReader>();
    let settings = reader.settings()?;
    if !settings.translate_titles {
        return Ok(());
    }
    let language = Language::resolve(settings.language).code();
    let translated = reader
        .translate(&app.state::<Translation>().0, language)
        .await?;
    if translated > 0 {
        news::changed(app).await?;
    }
    Ok(())
}
