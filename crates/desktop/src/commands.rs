use std::time::Instant;

use app_core::{ArticleState, CheckOutcome, Error, Headline, SettingsPatch, Site};
use app_locale::Language;
use chrono::Local;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::appearance::{self, Appearance};
use crate::bookmark::Bookmark;
use crate::dismissal::{LastDismissed, UNDO_WINDOW};
use crate::listening::{Listening, Status};
use crate::playback::Control;
use crate::preferences::Preferences;
use crate::{AppReader, autostart, news, preferences, sound, translation, window};

type CommandResult<T> = Result<T, String>;

fn code(error: Error) -> String {
    error.to_code()
}

#[tauri::command]
pub fn articles(reader: State<'_, AppReader>) -> CommandResult<Vec<Headline>> {
    let settings = reader.settings().map_err(code)?;
    let language = Language::resolve(settings.language);
    reader.headlines(language.code()).map_err(code)
}

#[tauri::command]
pub async fn dismiss(
    app: AppHandle,
    reader: State<'_, AppReader>,
    last_dismissed: State<'_, LastDismissed>,
    id: i64,
) -> CommandResult<()> {
    reader.mark(id, ArticleState::Dismissed).map_err(code)?;
    last_dismissed.record(id, Instant::now());
    news::changed(&app).await.map_err(code)?;
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(UNDO_WINDOW).await;
        if let Err(error) = news::changed(&app).await {
            eprintln!("dismissed article not cleaned up: {error}");
        }
    });
    Ok(())
}

#[tauri::command]
pub async fn restore(
    app: AppHandle,
    reader: State<'_, AppReader>,
    last_dismissed: State<'_, LastDismissed>,
    id: i64,
) -> CommandResult<()> {
    reader.restore(id).map_err(code)?;
    last_dismissed.forget();
    news::changed(&app).await.map_err(code)
}

#[tauri::command]
pub async fn open(
    app: AppHandle,
    reader: State<'_, AppReader>,
    listening: State<'_, Listening>,
    id: i64,
) -> CommandResult<()> {
    let article = reader.article(id).map_err(code)?;
    app.opener()
        .open_url(article.link, None::<&str>)
        .map_err(|_| "open_failed".to_owned())?;
    if listening.is_in_progress(id) {
        return Ok(());
    }
    reader.mark(id, ArticleState::Opened).map_err(code)?;
    news::changed(&app).await.map_err(code)
}

#[tauri::command]
pub async fn refresh(app: AppHandle) -> CommandResult<()> {
    match news::refresh(&app).await.map_err(code)?.outcome {
        CheckOutcome::Offline => Err("offline".into()),
        _ => Ok(()),
    }
}

#[tauri::command]
pub fn sites(reader: State<'_, AppReader>) -> CommandResult<Vec<Site>> {
    reader.sites().map_err(code)
}

#[tauri::command]
pub async fn add_site(
    app: AppHandle,
    reader: State<'_, AppReader>,
    address: String,
) -> CommandResult<Site> {
    let site = reader
        .add_site(&address, &Local::now())
        .await
        .map_err(code)?;
    news::changed(&app).await.map_err(code)?;
    translation::start(&app);
    Ok(site)
}

#[tauri::command]
pub async fn remove_site(
    app: AppHandle,
    reader: State<'_, AppReader>,
    id: i64,
) -> CommandResult<()> {
    reader.remove_site(id).map_err(code)?;
    news::changed(&app).await.map_err(code)
}

#[tauri::command]
pub async fn appearance() -> Appearance {
    let reading = tauri::async_runtime::spawn_blocking(appearance::read).await;
    reading.ok().and_then(Result::ok).unwrap_or_default()
}

#[tauri::command]
pub fn listening(listening: State<'_, Listening>) -> Option<Status> {
    listening.status()
}

#[tauri::command]
pub fn bookmarks(listening: State<'_, Listening>) -> Vec<Bookmark> {
    listening.bookmarks()
}

#[tauri::command]
pub fn listen(
    app: AppHandle,
    reader: State<'_, AppReader>,
    listening: State<'_, Listening>,
    id: i64,
    from_start: bool,
) -> CommandResult<()> {
    let article = reader.article(id).map_err(code)?;
    listening.start(&app, article.id, from_start);
    Ok(())
}

#[tauri::command]
pub fn listen_all(
    app: AppHandle,
    reader: State<'_, AppReader>,
    listening: State<'_, Listening>,
) -> CommandResult<()> {
    let articles = reader.unread().map_err(code)?;
    listening.start_journal(&app, articles.into_iter().map(|article| article.id));
    Ok(())
}

#[tauri::command]
pub fn skip(app: AppHandle, listening: State<'_, Listening>) {
    listening.skip(&app);
}

#[tauri::command]
pub fn toggle_pause(listening: State<'_, Listening>) {
    listening.control(Control::TogglePause);
}

#[tauri::command]
pub fn stop_listening(app: AppHandle, listening: State<'_, Listening>) {
    listening.stop(&app);
}

#[tauri::command]
pub fn preferences(app: AppHandle) -> CommandResult<Preferences> {
    preferences::current(&app).map_err(code)
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    reader: State<'_, AppReader>,
    patch: SettingsPatch,
) -> CommandResult<()> {
    reader.update_settings(&patch).map_err(code)?;
    preferences::changed(&app).await.map_err(code)?;
    if patch.translate_titles.is_some() || patch.language.is_some() || patch.assistant.is_some() {
        translation::start(&app);
    }
    Ok(())
}

#[tauri::command]
pub async fn set_autostart(app: AppHandle, enabled: bool) -> CommandResult<()> {
    autostart::set_enabled(enabled).map_err(|_| "autostart_failed".to_owned())?;
    preferences::changed(&app).await.map_err(code)
}

#[tauri::command]
pub fn preview_sound(reader: State<'_, AppReader>) -> CommandResult<()> {
    sound::preview_news(reader.settings().map_err(code)?.volume);
    Ok(())
}

#[tauri::command]
pub fn resize(app: AppHandle, height: i32) {
    window::resize(&app, height);
}

#[tauri::command]
pub fn hide(app: AppHandle) {
    window::hide(&app);
}
