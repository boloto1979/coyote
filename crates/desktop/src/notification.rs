use app_core::product;
use futures::channel::oneshot;
use notify_rust::{Hint, Notification};
use tauri::{AppHandle, Manager};

use crate::assets::Assets;
use crate::{sound, window};

const OPEN: &str = "default";

pub async fn send(app: AppHandle, count: usize, with_sound: bool) -> Result<(), String> {
    let icon = app
        .state::<Assets>()
        .app_icon
        .to_string_lossy()
        .into_owned();
    let (sender, receiver) = oneshot::channel();
    std::thread::spawn(move || {
        let shown = Notification::new()
            .appname(product::NAME)
            .summary(&summary(count))
            .icon(&format!("file://{icon}"))
            .hint(Hint::DesktopEntry(product::ID.into()))
            .hint(Hint::SuppressSound(true))
            .action(OPEN, "Abrir")
            .show();
        match shown {
            Ok(handle) => {
                if with_sound {
                    sound::announce_news();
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

fn summary(count: usize) -> String {
    match count {
        1 => "1 novidade hoje".into(),
        _ => format!("{count} novidades hoje"),
    }
}
