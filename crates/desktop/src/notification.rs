use app_core::{Settings, product};
use app_locale::Language;
use futures::channel::oneshot;
use notify_rust::{Hint, Notification};
use tauri::{AppHandle, Manager};

use crate::assets::Assets;
use crate::{sound, window};

const OPEN: &str = "default";

pub async fn send(app: AppHandle, count: usize, settings: Settings) -> Result<(), String> {
    let icon = app
        .state::<Assets>()
        .app_icon
        .to_string_lossy()
        .into_owned();
    let language = Language::resolve(settings.language);
    let (sender, receiver) = oneshot::channel();
    std::thread::spawn(move || {
        let shown = Notification::new()
            .appname(product::NAME)
            .summary(&language.count("notification.news", count))
            .icon(&format!("file://{icon}"))
            .hint(Hint::DesktopEntry(product::ID.into()))
            .hint(Hint::SuppressSound(true))
            .action(OPEN, language.text("notification.open"))
            .show();
        match shown {
            Ok(handle) => {
                if settings.sound {
                    sound::announce_news(settings.volume);
                }
                let _ = sender.send(Ok(()));
                handle.wait_for_action(|action| {
                    if action == OPEN {
                        window::show(&app);
                    }
                });
            }
            Err(error) => {
                let _ = sender.send(Err(error.to_string()));
            }
        }
    });
    receiver.await.map_err(|error| error.to_string())?
}
