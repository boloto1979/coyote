use std::io;
use std::path::{Path, PathBuf};

use app_core::product;

const IDLE_ICON: &str = include_str!("../../../assets/images/tray.svg");
const NEWS_ICON: &str = include_str!("../../../assets/images/tray-new.svg");
const APP_ICON: &[u8] = include_bytes!("../../../assets/images/coyote-icone-1024.png");

pub struct Assets {
    pub icon_theme: PathBuf,
    pub app_icon: PathBuf,
}

impl Assets {
    pub fn install(data_dir: &Path) -> io::Result<Self> {
        let icon_theme = data_dir.join("icons");
        let icons = icon_theme.join("hicolor/scalable/status");
        std::fs::create_dir_all(&icons)?;
        for (has_news, content) in [(false, IDLE_ICON), (true, NEWS_ICON)] {
            std::fs::write(
                icons.join(format!("{}.svg", tray_icon_name(has_news))),
                content,
            )?;
        }

        let app_icon = icon_theme.join(format!("{}.png", product::ID));
        std::fs::write(&app_icon, APP_ICON)?;

        Ok(Self {
            icon_theme,
            app_icon,
        })
    }
}

pub fn tray_icon_name(has_news: bool) -> String {
    let suffix = if has_news { "-new" } else { "" };
    format!("{}{suffix}-symbolic", product::SLUG)
}
