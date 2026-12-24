use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};

use app_core::{Article, ArticleState, FeedError, ListenError, Storyteller, VoiceSpeed, product};
use app_feeds::{Limits, WebArticles};
use app_narrator::Claude;
use app_voice::PiperVoice;
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::watch;

use crate::bookmark::Bookmark;
use crate::playback::{self, Control, Ending, Progress};
use crate::recordings::Recordings;
use crate::{AppReader, assistant, news};

const CHANGED: &str = "listening-changed";
const FAILED: &str = "listening-failed";
const BOOKMARKS_CHANGED: &str = "bookmarks-changed";
const BOOKMARK_INTERVAL: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Preparing,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    article_id: i64,
    phase: Phase,
    position: f64,
    duration: f64,
}

impl Status {
    fn bookmark(&self) -> Option<Bookmark> {
        Bookmark::new(self.article_id, self.position, self.duration)
    }
}

#[derive(Clone, Serialize)]
struct Failure {
    article_id: i64,
    code: String,
}

#[derive(Default)]
struct Session {
    id: u64,
    status: Option<Status>,
    task: Option<JoinHandle<()>>,
    controls: Option<Sender<Control>>,
    bookmarked: f64,
}

impl Session {
    fn end(&mut self) {
        self.id += 1;
        self.status = None;
        self.bookmarked = 0.0;
        if let Some(task) = self.task.take() {
            task.abort();
        }
        if let Some(controls) = self.controls.take() {
            let _ = controls.send(Control::Stop);
        }
    }
}

pub struct Listening {
    storyteller: Storyteller<WebArticles, Claude, PiperVoice>,
    recordings: Recordings,
    session: Mutex<Session>,
    speaking: watch::Sender<bool>,
}

impl Listening {
    pub fn new(recordings: Recordings) -> Result<Self, FeedError> {
        Ok(Self {
            storyteller: Storyteller::new(
                WebArticles::new(Limits::default())?,
                assistant::installed(),
                PiperVoice::new(voice_dir()),
            ),
            recordings,
            session: Mutex::default(),
            speaking: watch::Sender::new(false),
        })
    }

    pub fn status(&self) -> Option<Status> {
        self.session().status.clone()
    }

    pub fn speaking(&self) -> watch::Receiver<bool> {
        self.speaking.subscribe()
    }

    pub fn is_in_progress(&self, article_id: i64) -> bool {
        let current = self
            .session()
            .status
            .as_ref()
            .map(|status| status.article_id);
        current == Some(article_id) || self.recordings.bookmark(article_id).is_some()
    }

    pub fn bookmarks(&self) -> Vec<Bookmark> {
        self.recordings.bookmarks()
    }

    pub fn start(&self, app: &AppHandle, article: Article, speed: VoiceSpeed) {
        self.stop(app);
        self.begin(app, article, speed);
    }

    pub fn restart(&self, app: &AppHandle, article: Article, speed: VoiceSpeed) {
        self.stop(app);
        self.forget(app, article.id);
        self.begin(app, article, speed);
    }

    fn begin(&self, app: &AppHandle, article: Article, speed: VoiceSpeed) {
        let mut session = self.session();
        session.end();
        session.status = Some(Status {
            article_id: article.id,
            phase: Phase::Preparing,
            position: 0.0,
            duration: 0.0,
        });
        self.announce(app, &session);
        session.task = Some(tauri::async_runtime::spawn(prepare(
            app.clone(),
            session.id,
            article,
            speed,
        )));
    }

    pub fn toggle_pause(&self) {
        if let Some(controls) = &self.session().controls {
            let _ = controls.send(Control::TogglePause);
        }
    }

    pub fn stop(&self, app: &AppHandle) {
        self.stop_when(app, |_| true);
    }

    pub fn follow_list(&self, app: &AppHandle, articles: &[Article], recoverable: Option<i64>) {
        self.stop_when(app, |status| {
            articles
                .iter()
                .all(|article| article.id != status.article_id)
        });
        let listed = articles.iter().map(|article| article.id);
        if let Err(error) = self.recordings.keep_only(listed.chain(recoverable)) {
            eprintln!("old recordings not removed: {error}");
        }
    }

    fn stop_when(&self, app: &AppHandle, condition: impl FnOnce(&Status) -> bool) {
        let mut session = self.session();
        if session.status.as_ref().is_some_and(condition) {
            self.remember(&mut session);
            session.end();
            emit(app, BOOKMARKS_CHANGED, &self.bookmarks());
            self.announce(app, &session);
        }
    }

    fn remember(&self, session: &mut Session) {
        let Some(status) = &session.status else {
            return;
        };
        session.bookmarked = status.position;
        if let Some(bookmark) = status.bookmark()
            && let Err(error) = self.recordings.save_bookmark(&bookmark)
        {
            eprintln!("position not saved: {error}");
        }
    }

    fn forget(&self, app: &AppHandle, article_id: i64) {
        if let Err(error) = self.recordings.remove_bookmark(article_id) {
            eprintln!("position not removed: {error}");
        }
        emit(app, BOOKMARKS_CHANGED, &self.bookmarks());
    }

    async fn recording(
        &self,
        article: &Article,
        speed: VoiceSpeed,
    ) -> Result<Vec<u8>, ListenError> {
        if let Some(audio) = self.recordings.audio(article.id, speed) {
            return Ok(audio);
        }
        let script = self.script(article).await?;
        let audio = self.storyteller.speak(&script, speed).await?;
        if let Err(error) = self.recordings.save_audio(article.id, speed, &audio) {
            eprintln!("recording not saved: {error}");
        }
        Ok(audio)
    }

    async fn script(&self, article: &Article) -> Result<String, ListenError> {
        if let Some(script) = self.recordings.script(article.id) {
            return Ok(script);
        }
        let script = self
            .storyteller
            .script(&article.title, &article.link)
            .await?;
        if let Err(error) = self.recordings.save_script(article.id, &script) {
            eprintln!("script not saved: {error}");
        }
        Ok(script)
    }

    fn announce(&self, app: &AppHandle, session: &Session) {
        let speaking = session
            .status
            .as_ref()
            .is_some_and(|status| status.phase == Phase::Playing);
        self.speaking
            .send_if_modified(|current| std::mem::replace(current, speaking) != speaking);
        emit(app, CHANGED, &session.status);
    }

    fn attach(&self, id: u64) -> Option<Receiver<Control>> {
        let mut session = self.session();
        (session.id == id).then(|| {
            let (sender, receiver) = channel();
            session.controls = Some(sender);
            receiver
        })
    }

    fn advance(&self, app: &AppHandle, id: u64, progress: Progress) {
        let mut session = self.session();
        if session.id != id {
            return;
        }
        if let Some(status) = &mut session.status {
            status.phase = if progress.paused {
                Phase::Paused
            } else {
                Phase::Playing
            };
            status.position = progress.position.as_secs_f64();
            status.duration = progress.duration.as_secs_f64();
            if (status.position - session.bookmarked).abs() >= BOOKMARK_INTERVAL {
                self.remember(&mut session);
            }
        }
        self.announce(app, &session);
    }

    fn finish(&self, app: &AppHandle, id: u64) -> bool {
        let mut session = self.session();
        let current = session.id == id;
        if current {
            session.end();
            self.announce(app, &session);
        }
        current
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn prepare(app: AppHandle, id: u64, article: Article, speed: VoiceSpeed) {
    let listening = app.state::<Listening>();
    match listening.recording(&article, speed).await {
        Ok(audio) => {
            if let Some(controls) = listening.attach(id) {
                let app = app.clone();
                std::thread::spawn(move || play(&app, id, article.id, audio, &controls));
            }
        }
        Err(error) => fail(&app, id, article.id, &error),
    }
}

fn play(app: &AppHandle, id: u64, article_id: i64, audio: Vec<u8>, controls: &Receiver<Control>) {
    let listening = app.state::<Listening>();
    let start = listening
        .recordings
        .bookmark(article_id)
        .map_or(0.0, Bookmark::fraction);
    let ending = playback::play(audio, start, controls, |progress| {
        listening.advance(app, id, progress);
    });
    match ending {
        Ok(Ending::Finished) => {
            if listening.finish(app, id) {
                listening.forget(app, article_id);
                tauri::async_runtime::block_on(mark_heard(app, article_id));
            }
        }
        Ok(Ending::Stopped) => {}
        Err(error) => fail(
            app,
            id,
            article_id,
            &ListenError::Playback(error.to_string()),
        ),
    }
}

async fn mark_heard(app: &AppHandle, article_id: i64) {
    let marked = app
        .state::<AppReader>()
        .mark(article_id, ArticleState::Heard);
    let result = match marked {
        Ok(()) => news::changed(app).await,
        Err(error) => Err(error),
    };
    if let Err(error) = result {
        eprintln!("heard article not recorded: {error}");
    }
}

fn fail(app: &AppHandle, id: u64, article_id: i64, error: &ListenError) {
    eprintln!("listening failed: {error}");
    if app.state::<Listening>().finish(app, id) {
        let failure = Failure {
            article_id,
            code: error.to_code(),
        };
        emit(app, FAILED, &failure);
    }
}

fn emit(app: &AppHandle, event: &str, payload: &(impl Serialize + Clone)) {
    if let Err(error) = app.emit(event, payload.clone()) {
        eprintln!("event not delivered: {error}");
    }
}

fn voice_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_default()
        .join(product::SLUG)
        .join("voice")
}
