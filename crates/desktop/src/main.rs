mod appearance;
mod assets;
mod assistant;
mod autostart;
mod background;
mod bookmark;
mod bus;
mod commands;
mod dismissal;
mod listening;
mod media_player;
mod news;
mod notification;
mod playback;
mod preferences;
mod recordings;
mod sound;
mod translation;
mod tray;
mod window;

use std::path::PathBuf;

use app_core::{Reader, product};
use app_feeds::{Limits, WebFeeds};
use app_locale::Language;
use app_store::SqliteStore;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

use crate::assets::Assets;
use crate::dismissal::LastDismissed;
use crate::listening::Listening;
use crate::recordings::Recordings;
use crate::translation::Translation;
use crate::window::Dismissal;

pub type AppReader = Reader<WebFeeds, SqliteStore>;

const BACKGROUND_FLAG: &str = "--background";
const DATA_DIR_VARIABLE: &str = "APP_DATA_DIR";

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::articles,
            commands::dismiss,
            commands::restore,
            commands::open,
            commands::refresh,
            commands::sites,
            commands::add_site,
            commands::remove_site,
            commands::appearance,
            commands::listening,
            commands::bookmarks,
            commands::listen,
            commands::listen_all,
            commands::skip,
            commands::toggle_pause,
            commands::stop_listening,
            commands::preferences,
            commands::update_settings,
            commands::set_autostart,
            commands::preview_sound,
            commands::resize,
            commands::hide,
        ])
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Focused(false)) {
                window::dismiss(window.app_handle());
            }
        })
        .setup(|app| setup(app.handle()))
        .build(tauri::generate_context!())
        .expect("application failed to start");

    app.run(|_, event| {
        if let RunEvent::ExitRequested {
            api, code: None, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = data_dir()?;
    let reader: AppReader = Reader::new(
        WebFeeds::new(Limits::default())?,
        SqliteStore::open(&data_dir.join("data.db"))?,
    );
    let assets = Assets::install(&data_dir)?;
    let has_news = !reader.unread()?.is_empty();
    let language = Language::resolve(reader.settings()?.language);
    app.manage(reader);
    app.manage(Listening::new(Recordings::new(data_dir.join("audio")))?);
    app.manage(Translation::default());
    app.manage(LastDismissed::default());

    app.manage(Dismissal::default());
    window::create(app)?;
    match tray::create(app, &assets.icon_theme, has_news, language) {
        Ok(tray) => {
            app.manage(tray);
        }
        Err(error) => eprintln!("tray unavailable: {error}"),
    }
    app.manage(assets);
    match bus::serve(app) {
        Ok(bus) => {
            app.manage(bus);
        }
        Err(error) => eprintln!("bus unavailable: {error}"),
    }
    media_player::start(app.clone());
    appearance::watch(app.clone());
    background::start(app.clone());
    translation::start(app);

    if !std::env::args().any(|argument| argument == BACKGROUND_FLAG) {
        window::show(app);
    }
    Ok(())
}

fn data_dir() -> Result<PathBuf, &'static str> {
    std::env::var_os(DATA_DIR_VARIABLE)
        .map(PathBuf::from)
        .or_else(|| dirs::data_dir().map(|path| path.join(product::SLUG)))
        .ok_or("data directory not found")
}

#[cfg(test)]
mod tests {
    use app_core::product;

    #[test]
    fn bundle_matches_product() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("valid config");
        assert_eq!(config["productName"], product::NAME);
        assert_eq!(config["identifier"], product::ID);
    }
}
