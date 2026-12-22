use serde::Serialize;
use tauri::{AppHandle, Emitter};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedValue;

const CHANGED: &str = "appearance-changed";
const NAMESPACE: &str = "org.freedesktop.appearance";
const PREFERS_DARK: u32 = 1;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Appearance {
    pub dark: bool,
    pub accent: Option<(f64, f64, f64)>,
}

pub fn read() -> zbus::Result<Appearance> {
    let connection = Connection::session()?;
    let settings = settings(&connection)?;
    let scheme = value(&settings, "color-scheme").and_then(|value| u32::try_from(value).ok());
    let accent = value(&settings, "accent-color")
        .and_then(|value| <(f64, f64, f64)>::try_from(value).ok())
        .filter(|(red, green, blue)| [red, green, blue].iter().all(|c| (0.0..=1.0).contains(*c)));
    Ok(Appearance {
        dark: scheme == Some(PREFERS_DARK),
        accent,
    })
}

pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        if let Err(error) = forward_changes(&app) {
            eprintln!("appearance changes unavailable: {error}");
        }
    });
}

fn forward_changes(app: &AppHandle) -> zbus::Result<()> {
    let connection = Connection::session()?;
    let settings = settings(&connection)?;
    for signal in settings.receive_signal_with_args("SettingChanged", &[(0, NAMESPACE)])? {
        drop(signal);
        if let Err(error) = app.emit(CHANGED, read()?) {
            eprintln!("event not delivered: {error}");
        }
    }
    Ok(())
}

fn settings(connection: &Connection) -> zbus::Result<Proxy<'_>> {
    Proxy::new(
        connection,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )
}

fn value(settings: &Proxy<'_>, key: &str) -> Option<OwnedValue> {
    settings.call("ReadOne", &(NAMESPACE, key)).ok()
}
