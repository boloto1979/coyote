use std::time::Instant;

use app_core::{Error, RefreshReport};
use chrono::Local;
use tauri::{AppHandle, Emitter, Manager};

use crate::dismissal::LastDismissed;
use crate::listening::Listening;
use crate::tray::TrayHandle;
use crate::{AppReader, bus, translation};

const CHANGED: &str = "news-changed";

pub async fn refresh(app: &AppHandle) -> Result<RefreshReport, Error> {
    let report = app.state::<AppReader>().refresh(&Local::now()).await?;
    changed(app).await?;
    translation::start(app);
    Ok(report)
}

pub async fn changed(app: &AppHandle) -> Result<(), Error> {
    let articles = app.state::<AppReader>().unread()?;
    let recoverable = app.state::<LastDismissed>().recoverable(Instant::now());
    app.state::<Listening>()
        .follow_list(app, &articles, recoverable);
    if let Some(tray) = app.try_state::<TrayHandle>() {
        tray.set_has_news(!articles.is_empty()).await;
    }
    bus::status_changed(app).await?;
    if let Err(error) = app.emit(CHANGED, ()) {
        eprintln!("event not delivered: {error}");
    }
    Ok(())
}
