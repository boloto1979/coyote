use app_core::{Error, product};
use app_locale::Language;
use tauri::{AppHandle, Manager};
use tokio::sync::watch;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, connection, fdo, interface};

use crate::listening::Listening;
use crate::{AppReader, news, window};

const PATH: &str = "/io/github/boloto1979/Coyote";

struct ReaderService {
    app: AppHandle,
}

#[interface(name = "io.github.boloto1979.Coyote")]
impl ReaderService {
    fn toggle(&self) {
        window::toggle(&self.app);
    }

    fn refresh(&self) {
        let app = self.app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(error) = news::refresh(&app).await {
                eprintln!("refresh failed: {error}");
            }
        });
    }

    fn quit(&self) {
        self.app.exit(0);
    }

    fn status(&self) -> fdo::Result<(u32, String)> {
        status(&self.app).map_err(|error| fdo::Error::Failed(error.to_string()))
    }

    fn speaking(&self) -> bool {
        *self.app.state::<Listening>().speaking().borrow()
    }

    #[zbus(signal)]
    async fn speaking_changed(emitter: &SignalEmitter<'_>, speaking: bool) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_changed(
        emitter: &SignalEmitter<'_>,
        unread: u32,
        language: String,
    ) -> zbus::Result<()>;
}

pub struct BusHandle(Connection);

pub fn serve(app: &AppHandle) -> zbus::Result<BusHandle> {
    let service = ReaderService { app: app.clone() };
    let connection = tauri::async_runtime::block_on(async {
        connection::Builder::session()?
            .serve_at(PATH, service)?
            .name(product::ID)?
            .build()
            .await
    })?;
    let speaking = app.state::<Listening>().speaking();
    tauri::async_runtime::spawn(forward_speaking(connection.clone(), speaking));
    Ok(BusHandle(connection))
}

async fn forward_speaking(connection: Connection, mut speaking: watch::Receiver<bool>) {
    while speaking.changed().await.is_ok() {
        let current = *speaking.borrow_and_update();
        if let Err(error) = emit_speaking(&connection, current).await {
            eprintln!("speaking not announced: {error}");
        }
    }
}

async fn emit_speaking(connection: &Connection, speaking: bool) -> zbus::Result<()> {
    let emitter = SignalEmitter::new(connection, PATH)?;
    ReaderService::speaking_changed(&emitter, speaking).await
}

pub async fn status_changed(app: &AppHandle) -> Result<(), Error> {
    let Some(bus) = app.try_state::<BusHandle>() else {
        return Ok(());
    };
    let (unread, language) = status(app)?;
    if let Err(error) = emit(&bus.0, unread, language).await {
        eprintln!("status not announced: {error}");
    }
    Ok(())
}

async fn emit(connection: &Connection, unread: u32, language: String) -> zbus::Result<()> {
    let emitter = SignalEmitter::new(connection, PATH)?;
    ReaderService::status_changed(&emitter, unread, language).await
}

fn status(app: &AppHandle) -> Result<(u32, String), Error> {
    let reader = app.state::<AppReader>();
    let unread = u32::try_from(reader.unread()?.len()).unwrap_or(u32::MAX);
    let language = Language::resolve(reader.settings()?.language);
    Ok((unread, language.code().to_owned()))
}
