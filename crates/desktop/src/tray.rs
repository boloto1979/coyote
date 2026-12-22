use std::path::Path;

use app_core::product;
use app_locale::Language;
use ksni::menu::StandardItem;
use ksni::{Handle, MenuItem, Tray, TrayMethods};
use tauri::AppHandle;

use crate::assets::tray_icon_name;
use crate::{news, window};

pub struct AppTray {
    app: AppHandle,
    icons: String,
    has_news: bool,
    language: Language,
}

pub struct TrayHandle(Handle<AppTray>);

impl TrayHandle {
    pub async fn set_has_news(&self, has_news: bool) {
        self.0.update(|tray| tray.has_news = has_news).await;
    }

    pub async fn set_language(&self, language: Language) {
        self.0.update(|tray| tray.language = language).await;
    }
}

impl Tray for AppTray {
    fn id(&self) -> String {
        product::ID.into()
    }

    fn title(&self) -> String {
        product::NAME.into()
    }

    fn icon_theme_path(&self) -> String {
        self.icons.clone()
    }

    fn icon_name(&self) -> String {
        tray_icon_name(self.has_news)
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        window::toggle(&self.app);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            self.item("tray.open", |tray| window::show(&tray.app)),
            self.item("tray.refresh", |tray| {
                let app = tray.app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(error) = news::refresh(&app).await {
                        eprintln!("refresh failed: {error}");
                    }
                });
            }),
            self.item("tray.quit", |tray| tray.app.exit(0)),
        ]
    }
}

impl AppTray {
    fn item(&self, key: &str, action: fn(&mut Self)) -> MenuItem<Self> {
        StandardItem {
            label: self.language.text(key).into(),
            activate: Box::new(action),
            ..Default::default()
        }
        .into()
    }
}

pub fn create(
    app: &AppHandle,
    icon_theme: &Path,
    has_news: bool,
    language: Language,
) -> Result<TrayHandle, ksni::Error> {
    let tray = AppTray {
        app: app.clone(),
        icons: icon_theme.to_string_lossy().into_owned(),
        has_news,
        language,
    };
    let handle = tauri::async_runtime::block_on(tray.assume_sni_available(true).spawn())?;
    Ok(TrayHandle(handle))
}
