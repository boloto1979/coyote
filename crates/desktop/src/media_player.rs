use std::collections::HashMap;

use app_core::{Error, Headline, product};
use app_locale::Language;
use tauri::{AppHandle, Manager};
use zbus::zvariant::{ObjectPath, OwnedValue, Value};
use zbus::{Connection, connection, interface};

use crate::listening::{Listening, Phase, Status};
use crate::playback::Control;
use crate::{AppReader, window};

const PATH: &str = "/org/mpris/MediaPlayer2";
const NAME_PREFIX: &str = "org.mpris.MediaPlayer2";
const MICROSECONDS: f64 = 1_000_000.0;

struct Identity {
    app: AppHandle,
}

#[interface(name = "org.mpris.MediaPlayer2")]
impl Identity {
    fn raise(&self) {
        window::show(&self.app);
    }

    fn quit(&self) {}

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn can_raise(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn identity(&self) -> &str {
        product::NAME
    }

    #[zbus(property)]
    fn desktop_entry(&self) -> &str {
        product::ID
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        Vec::new()
    }

    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        Vec::new()
    }
}

struct Player {
    app: AppHandle,
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn next(&self) {
        if self.can_go_next() {
            self.listening().skip(&self.app);
        }
    }

    fn previous(&self) {}

    fn pause(&self) {
        self.listening().control(Control::Pause);
    }

    fn play_pause(&self) {
        self.listening().control(Control::TogglePause);
    }

    fn play(&self) {
        self.listening().control(Control::Resume);
    }

    fn stop(&self) {
        self.listening().stop(&self.app);
    }

    fn seek(&self, _offset: i64) {}

    fn set_position(&self, _track: ObjectPath<'_>, _position: i64) {}

    fn open_uri(&self, _uri: &str) {}

    #[zbus(property)]
    fn playback_status(&self) -> &str {
        match self.listening().status().map(|status| status.phase) {
            Some(Phase::Playing) => "Playing",
            Some(Phase::Preparing | Phase::Paused) => "Paused",
            None => "Stopped",
        }
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let status = self.listening().status();
        status.map_or_else(HashMap::new, |status| describe(&self.app, &status))
    }

    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> i64 {
        let status = self.listening().status();
        status.map_or(0, |status| microseconds(status.position))
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        let now_playing = *self.listening().now_playing().borrow();
        now_playing.is_some_and(|playing| playing.has_next)
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn can_play(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_pause(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_seek(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
}

impl Player {
    fn listening(&self) -> tauri::State<'_, Listening> {
        self.app.state()
    }
}

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(error) = follow(app).await {
            eprintln!("media keys unavailable: {error}");
        }
    });
}

async fn follow(app: AppHandle) -> zbus::Result<()> {
    let mut now_playing = app.state::<Listening>().now_playing();
    let connection = connection::Builder::session()?
        .serve_at(PATH, Identity { app: app.clone() })?
        .serve_at(PATH, Player { app })?
        .build()
        .await?;
    let name = format!("{NAME_PREFIX}.{}", product::SLUG);
    let mut visible = false;
    while now_playing.changed().await.is_ok() {
        let active = now_playing.borrow_and_update().is_some();
        announce(&connection).await?;
        if active && !visible {
            connection.request_name(name.as_str()).await?;
        } else if visible && !active {
            connection.release_name(name.as_str()).await?;
        }
        visible = active;
    }
    Ok(())
}

async fn announce(connection: &Connection) -> zbus::Result<()> {
    let service = connection
        .object_server()
        .interface::<_, Player>(PATH)
        .await?;
    let player = service.get().await;
    let emitter = service.signal_emitter();
    player.metadata_changed(emitter).await?;
    player.can_go_next_changed(emitter).await?;
    player.playback_status_changed(emitter).await
}

fn describe(app: &AppHandle, status: &Status) -> HashMap<String, OwnedValue> {
    let headline = headline(app, status.article_id).ok().flatten();
    let track = format!("/article/{}", status.article_id);
    let mut fields = vec![
        (
            "mpris:trackid",
            ObjectPath::try_from(track).ok().map(Value::from),
        ),
        ("mpris:length", Some(microseconds(status.duration).into())),
    ];
    if let Some(Headline {
        article,
        translation,
    }) = headline
    {
        let title = translation.unwrap_or(article.title);
        fields.push(("xesam:title", Some(title.into())));
        fields.push(("xesam:artist", Some(vec![article.site_name].into())));
    }
    fields
        .into_iter()
        .filter_map(|(key, value)| Some((key.to_owned(), value?.try_to_owned().ok()?)))
        .collect()
}

fn headline(app: &AppHandle, article_id: i64) -> Result<Option<Headline>, Error> {
    let reader = app.state::<AppReader>();
    let language = Language::resolve(reader.settings()?.language);
    let headlines = reader.headlines(language.code())?;
    Ok(headlines
        .into_iter()
        .find(|headline| headline.article.id == article_id))
}

#[allow(clippy::cast_possible_truncation)]
fn microseconds(seconds: f64) -> i64 {
    (seconds * MICROSECONDS) as i64
}
