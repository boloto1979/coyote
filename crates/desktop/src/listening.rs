use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};

use app_core::{
    Article, ArticleState, AssistantChoice, Error, FeedError, Journal, ListenError, Place,
    Storyteller, product,
};
use app_feeds::{Limits, WebArticles};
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
    pub article_id: i64,
    pub phase: Phase,
    pub position: f64,
    pub duration: f64,
    pub journal: Option<Place>,
}

impl Status {
    fn bookmark(&self) -> Option<Bookmark> {
        Bookmark::new(self.article_id, self.position, self.duration)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NowPlaying {
    pub article_id: i64,
    pub phase: Phase,
    pub has_next: bool,
}

#[derive(Clone, Serialize)]
struct Failure {
    article_id: i64,
    code: String,
}

struct Preload {
    article_id: i64,
    task: JoinHandle<()>,
}

impl Preload {
    fn start(app: &AppHandle, article_id: i64) -> Self {
        let app = app.clone();
        let task = tauri::async_runtime::spawn(async move {
            let listening = app.state::<Listening>();
            if let Err(error) = listening.recording(&app, article_id).await {
                eprintln!("next article not prepared: {error}");
                if matches!(&error, Error::Assistant(reason) if reason.is_lasting()) {
                    listening.discard(&app, article_id);
                    report_failure(&app, article_id, &error);
                }
            }
        });
        Self { article_id, task }
    }
}

impl Drop for Preload {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[derive(Default)]
struct Session {
    id: u64,
    status: Option<Status>,
    task: Option<JoinHandle<()>>,
    controls: Option<Sender<Control>>,
    bookmarked: f64,
    journal: Option<Journal>,
    preload: Option<Preload>,
}

impl Session {
    fn interrupt(&mut self) {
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

    fn end(&mut self) {
        self.interrupt();
        self.journal = None;
        self.preload = None;
    }

    fn upcoming(&self) -> Option<i64> {
        self.journal.as_ref().and_then(Journal::upcoming)
    }

    fn advance_journal(&mut self) -> Option<i64> {
        self.journal.as_mut().and_then(Journal::advance)
    }

    fn now_playing(&self) -> Option<NowPlaying> {
        self.status.as_ref().map(|status| NowPlaying {
            article_id: status.article_id,
            phase: status.phase,
            has_next: self.upcoming().is_some(),
        })
    }
}

pub struct Listening {
    storyteller: Storyteller<WebArticles, PiperVoice>,
    recordings: Recordings,
    preparation: tokio::sync::Mutex<()>,
    session: Mutex<Session>,
    now_playing: watch::Sender<Option<NowPlaying>>,
}

impl Listening {
    pub fn new(recordings: Recordings) -> Result<Self, FeedError> {
        Ok(Self {
            storyteller: Storyteller::new(
                WebArticles::new(Limits::default())?,
                PiperVoice::new(voice_dir()),
            ),
            recordings,
            preparation: tokio::sync::Mutex::default(),
            session: Mutex::default(),
            now_playing: watch::Sender::new(None),
        })
    }

    pub fn status(&self) -> Option<Status> {
        self.session().status.clone()
    }

    pub fn now_playing(&self) -> watch::Receiver<Option<NowPlaying>> {
        self.now_playing.subscribe()
    }

    pub fn is_speaking(&self) -> bool {
        speaks(*self.now_playing.borrow())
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

    pub fn start(&self, app: &AppHandle, article_id: i64, from_start: bool) {
        let mut session = self.session();
        self.remember(&mut session);
        if from_start {
            self.forget(article_id);
        }
        if let Some(journal) = &mut session.journal {
            journal.play_now(article_id);
        }
        self.play(app, &mut session, article_id);
        self.announce_bookmarks(app);
    }

    pub fn start_journal(&self, app: &AppHandle, article_ids: impl IntoIterator<Item = i64>) {
        let mut session = self.session();
        self.remember(&mut session);
        session.end();
        let journal = Journal::new(article_ids);
        let first = journal.current();
        session.journal = Some(journal);
        self.play_or_end(app, &mut session, first);
        self.announce_bookmarks(app);
    }

    pub fn skip(&self, app: &AppHandle) {
        let mut session = self.session();
        if session.journal.is_none() {
            return;
        }
        self.remember(&mut session);
        let next = session.advance_journal();
        self.play_or_end(app, &mut session, next);
        self.announce_bookmarks(app);
    }

    pub fn control(&self, control: Control) {
        if let Some(controls) = &self.session().controls {
            let _ = controls.send(control);
        }
    }

    pub fn stop(&self, app: &AppHandle) {
        let mut session = self.session();
        if session.status.is_some() {
            self.remember(&mut session);
            self.play_or_end(app, &mut session, None);
            self.announce_bookmarks(app);
        }
    }

    pub fn follow_list(&self, app: &AppHandle, articles: &[Article], recoverable: Option<i64>) {
        let listed: HashSet<_> = articles.iter().map(|article| article.id).collect();
        self.leave_unlisted(app, &listed);
        if let Err(error) = self
            .recordings
            .keep_only(listed.into_iter().chain(recoverable))
        {
            eprintln!("old recordings not removed: {error}");
        }
    }

    fn leave_unlisted(&self, app: &AppHandle, listed: &HashSet<i64>) {
        let mut session = self.session();
        let Some(current) = session.status.as_ref().map(|status| status.article_id) else {
            return;
        };
        if let Some(journal) = &mut session.journal {
            journal.keep_only(listed);
        }
        if listed.contains(&current) {
            self.announce(app, &mut session);
        } else {
            self.remember(&mut session);
            let next = session.journal.as_ref().and_then(Journal::current);
            self.play_or_end(app, &mut session, next);
            self.announce_bookmarks(app);
        }
    }

    fn discard(&self, app: &AppHandle, article_id: i64) {
        let mut session = self.session();
        if session.upcoming() != Some(article_id) {
            return;
        }
        if let Some(journal) = &mut session.journal {
            journal.discard(article_id);
        }
        self.announce(app, &mut session);
    }

    fn play_or_end(&self, app: &AppHandle, session: &mut Session, article_id: Option<i64>) {
        if let Some(article_id) = article_id {
            self.play(app, session, article_id);
        } else {
            session.end();
            self.announce(app, session);
        }
    }

    fn play(&self, app: &AppHandle, session: &mut Session, article_id: i64) {
        session.interrupt();
        session
            .preload
            .take_if(|preload| preload.article_id != article_id);
        session.status = Some(Status {
            article_id,
            phase: Phase::Preparing,
            position: 0.0,
            duration: 0.0,
            journal: None,
        });
        self.announce(app, session);
        session.task = Some(tauri::async_runtime::spawn(prepare(
            app.clone(),
            session.id,
            article_id,
        )));
    }

    fn preload_upcoming(app: &AppHandle, session: &mut Session) {
        let upcoming = session.upcoming();
        let preloaded = session.preload.as_ref().map(|preload| preload.article_id);
        if preloaded != upcoming {
            session.preload = upcoming.map(|article_id| Preload::start(app, article_id));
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

    fn forget(&self, article_id: i64) {
        if let Err(error) = self.recordings.remove_bookmark(article_id) {
            eprintln!("position not removed: {error}");
        }
    }

    fn announce_bookmarks(&self, app: &AppHandle) {
        emit(app, BOOKMARKS_CHANGED, &self.bookmarks());
    }

    async fn recording(&self, app: &AppHandle, article_id: i64) -> Result<Vec<u8>, Error> {
        let _turn = self.preparation.lock().await;
        let reader = app.state::<AppReader>();
        let article = reader.article(article_id)?;
        let settings = reader.settings()?;
        let speed = settings.voice_speed;
        if let Some(audio) = self.recordings.audio(article.id, speed) {
            return Ok(audio);
        }
        let script = self.script(&article, settings.assistant).await?;
        let audio = self.storyteller.speak(&script, speed).await?;
        if let Err(error) = self.recordings.save_audio(article.id, speed, &audio) {
            eprintln!("recording not saved: {error}");
        }
        Ok(audio)
    }

    async fn script(
        &self,
        article: &Article,
        choice: AssistantChoice,
    ) -> Result<String, ListenError> {
        if let Some(script) = self.recordings.script(article.id) {
            return Ok(script);
        }
        let script = self
            .storyteller
            .script(&assistant::chosen(choice), &article.title, &article.link)
            .await?;
        if let Err(error) = self.recordings.save_script(article.id, &script) {
            eprintln!("script not saved: {error}");
        }
        Ok(script)
    }

    fn announce(&self, app: &AppHandle, session: &mut Session) {
        let place = session.journal.as_ref().map(Journal::place);
        if let Some(status) = &mut session.status {
            status.journal = place;
        }
        let now_playing = session.now_playing();
        self.now_playing
            .send_if_modified(|current| std::mem::replace(current, now_playing) != now_playing);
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
        if !progress.paused {
            Self::preload_upcoming(app, &mut session);
        }
        self.announce(app, &mut session);
    }

    fn finish(&self, app: &AppHandle, id: u64, goes_on: bool) -> bool {
        let mut session = self.session();
        let current = session.id == id;
        if current {
            let next = session.advance_journal().filter(|_| goes_on);
            self.play_or_end(app, &mut session, next);
        }
        current
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn prepare(app: AppHandle, id: u64, article_id: i64) {
    let listening = app.state::<Listening>();
    match listening.recording(&app, article_id).await {
        Ok(audio) => {
            if let Some(controls) = listening.attach(id) {
                let app = app.clone();
                std::thread::spawn(move || play(&app, id, article_id, audio, &controls));
            }
        }
        Err(error) => fail(&app, id, article_id, &error),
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
            if listening.finish(app, id, true) {
                listening.forget(article_id);
                listening.announce_bookmarks(app);
                tauri::async_runtime::block_on(mark_heard(app, article_id));
            }
        }
        Ok(Ending::Stopped) => {}
        Err(error) => fail(
            app,
            id,
            article_id,
            &ListenError::Playback(error.to_string()).into(),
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

fn fail(app: &AppHandle, id: u64, article_id: i64, error: &Error) {
    eprintln!("listening failed: {error}");
    let goes_on = !error.affects_every_article();
    if app.state::<Listening>().finish(app, id, goes_on) {
        report_failure(app, article_id, error);
    }
}

fn report_failure(app: &AppHandle, article_id: i64, error: &Error) {
    let failure = Failure {
        article_id,
        code: error.to_code(),
    };
    emit(app, FAILED, &failure);
}

pub fn speaks(now_playing: Option<NowPlaying>) -> bool {
    now_playing.is_some_and(|playing| playing.phase == Phase::Playing)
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
