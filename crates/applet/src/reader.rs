use std::time::Duration;

use app_core::{LanguageChoice, product};
use app_locale::Language;
use futures::{SinkExt, Stream, StreamExt, channel::mpsc::Sender};
use zbus::fdo::DBusProxy;
use zbus::names::BusName;

const RETRY: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    pub running: bool,
    pub unread: u32,
    pub speaking: bool,
    pub language: Language,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            running: false,
            unread: 0,
            speaking: false,
            language: Language::resolve(LanguageChoice::System),
        }
    }
}

impl Status {
    fn running(unread: u32, language: &str, speaking: bool) -> Self {
        Self {
            running: true,
            unread,
            speaking,
            language: Language::resolve(LanguageChoice::parse(language).unwrap_or_default()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Request {
    Toggle,
    Refresh,
    Quit,
}

#[zbus::proxy(
    interface = "io.github.boloto1979.Coyote",
    default_service = "io.github.boloto1979.Coyote",
    default_path = "/io/github/boloto1979/Coyote"
)]
trait Reader {
    fn toggle(&self) -> zbus::Result<()>;
    fn refresh(&self) -> zbus::Result<()>;
    fn quit(&self) -> zbus::Result<()>;
    fn status(&self) -> zbus::Result<(u32, String)>;
    fn speaking(&self) -> zbus::Result<bool>;
    #[zbus(signal)]
    fn speaking_changed(&self, speaking: bool) -> zbus::Result<()>;
    #[zbus(signal)]
    fn status_changed(&self, unread: u32, language: String) -> zbus::Result<()>;
}

pub async fn send(request: Request) -> zbus::Result<()> {
    let connection = zbus::Connection::session().await?;
    let reader = ReaderProxy::new(&connection).await?;
    match request {
        Request::Toggle => reader.toggle().await,
        Request::Refresh => reader.refresh().await,
        Request::Quit => reader.quit().await,
    }
}

pub fn statuses() -> impl Stream<Item = Status> {
    cosmic::iced::stream::channel(8, |mut output: Sender<Status>| async move {
        loop {
            if let Err(error) = watch(&mut output).await {
                eprintln!("reader not observed: {error}");
            }
            tokio::time::sleep(RETRY).await;
        }
    })
}

async fn watch(output: &mut Sender<Status>) -> zbus::Result<()> {
    let connection = zbus::Connection::session().await?;
    let reader = ReaderProxy::new(&connection).await?;
    let mut changes = reader.receive_status_changed().await?;
    let mut voices = reader.receive_speaking_changed().await?;
    let mut owners = reader.inner().receive_owner_changed().await?;
    let name = BusName::try_from(product::ID)?;
    let running = DBusProxy::new(&connection)
        .await?
        .name_has_owner(name)
        .await?;
    let mut status = current(&reader, running).await?;
    publish(output, status).await;

    loop {
        status = tokio::select! {
            Some(owner) = owners.next() => current(&reader, owner.is_some()).await?,
            Some(change) = changes.next() => {
                let change = change.args()?;
                Status::running(change.unread, &change.language, status.speaking)
            }
            Some(voice) = voices.next() => Status {
                speaking: voice.args()?.speaking,
                ..status
            },
            else => return Ok(()),
        };
        publish(output, status).await;
    }
}

async fn current(reader: &ReaderProxy<'_>, running: bool) -> zbus::Result<Status> {
    if !running {
        return Ok(Status::default());
    }
    let (unread, language) = reader.status().await?;
    let speaking = reader.speaking().await.unwrap_or(false);
    Ok(Status::running(unread, &language, speaking))
}

async fn publish(output: &mut Sender<Status>, status: Status) {
    if output.send(status).await.is_err() {
        eprintln!("status not delivered");
    }
}
