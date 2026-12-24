#![allow(clippy::unwrap_used)]

use std::collections::HashMap;
use std::sync::Mutex;

use app_core::{
    ArticleState, AssistantChoice, CheckOutcome, EditionDay, Error, FeedEntry, FeedError,
    FeedSource, FetchedFeed, LanguageChoice, ListenError, NewSite, Reader, RefreshReport, Schedule,
    Settings, SettingsPatch, Theme, Translator, VoiceSpeed,
};
use app_store::SqliteStore;
use chrono::{DateTime, FixedOffset, TimeDelta};

type Outcome = Result<FetchedFeed, FeedError>;

#[derive(Default)]
struct FakeFeeds(Mutex<HashMap<String, Outcome>>);

impl FakeFeeds {
    fn set(&self, url: &str, keys: impl IntoIterator<Item = usize>) {
        let entries = keys
            .into_iter()
            .map(|key| FeedEntry {
                key: key.to_string(),
                title: format!("{url} {key}"),
                link: format!("https://{url}/{key}"),
                published_at: None,
            })
            .collect();
        let feed = FetchedFeed {
            site: NewSite {
                name: url.into(),
                feed_url: url.into(),
                icon_url: None,
            },
            entries,
        };
        self.0.lock().unwrap().insert(url.into(), Ok(feed));
    }

    fn fail(&self, url: &str, error: FeedError) {
        self.0.lock().unwrap().insert(url.into(), Err(error));
    }
}

impl FeedSource for &FakeFeeds {
    async fn discover(&self, address: &str) -> Outcome {
        self.fetch(address).await
    }

    async fn fetch(&self, feed_url: &str) -> Outcome {
        self.0.lock().unwrap()[feed_url].clone()
    }
}

fn at(moment: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(&format!("{moment}:00-03:00")).unwrap()
}

fn reader(feeds: &FakeFeeds) -> Reader<&FakeFeeds, SqliteStore> {
    Reader::new(feeds, SqliteStore::in_memory().unwrap())
}

fn titles(reader: &Reader<&FakeFeeds, SqliteStore>) -> Vec<String> {
    reader
        .unread()
        .unwrap()
        .into_iter()
        .map(|article| article.title)
        .collect()
}

fn from(reader: &Reader<&FakeFeeds, SqliteStore>, site: &str) -> usize {
    titles(reader)
        .iter()
        .filter(|title| title.starts_with(site))
        .count()
}

fn completed(added: usize) -> RefreshReport {
    RefreshReport {
        outcome: CheckOutcome::Completed,
        added,
    }
}

#[test]
fn day_starts_at_five() {
    let before = EditionDay::of(&at("2026-12-22T04:59"));
    let after = EditionDay::of(&at("2026-12-22T05:00"));
    assert_eq!(before.to_string(), "2026-12-21");
    assert_eq!(after.to_string(), "2026-12-22");
}

#[tokio::test]
async fn single_site_fills_the_day_in_feed_order() {
    let feeds = FakeFeeds::default();
    feeds.set("a", 1..=22);
    let reader = reader(&feeds);
    let now = at("2026-12-22T08:00");
    reader.add_site("a", &now).await.unwrap();

    let expected: Vec<_> = (1..=20).map(|key| format!("a {key}")).collect();
    assert_eq!(titles(&reader), expected);

    feeds.set("a", 30..=35);
    assert_eq!(reader.refresh(&now).await.unwrap(), completed(0));
}

#[tokio::test]
async fn busier_sites_fill_the_places_left_by_others() {
    let feeds = FakeFeeds::default();
    let reader = reader(&feeds);
    for (site, available) in [("a", 2), ("b", 30), ("c", 30)] {
        feeds.set(site, []);
        reader
            .add_site(site, &at("2026-12-21T08:00"))
            .await
            .unwrap();
        feeds.set(site, 1..=available);
    }

    let report = reader.refresh(&at("2026-12-22T08:00")).await.unwrap();
    assert_eq!(report, completed(20));
    assert_eq!(["a", "b", "c"].map(|site| from(&reader, site)), [2, 9, 9]);
}

#[tokio::test]
async fn articles_over_the_limit_do_not_return_the_next_day() {
    let feeds = FakeFeeds::default();
    let reader = reader(&feeds);
    feeds.set("a", []);
    reader.add_site("a", &at("2026-12-21T08:00")).await.unwrap();
    reader
        .update_settings(&SettingsPatch {
            daily_limit: Some(10),
            ..Default::default()
        })
        .unwrap();

    feeds.set("a", 1..=25);
    let today = at("2026-12-22T08:00");
    assert_eq!(reader.refresh(&today).await.unwrap(), completed(10));

    reader
        .update_settings(&SettingsPatch {
            daily_limit: Some(20),
            ..Default::default()
        })
        .unwrap();
    feeds.set("a", 1..=40);
    assert_eq!(reader.refresh(&today).await.unwrap(), completed(10));

    let tomorrow = at("2026-12-23T08:00");
    assert_eq!(reader.refresh(&tomorrow).await.unwrap(), completed(0));
    feeds.set("a", 1..=41);
    assert_eq!(reader.refresh(&tomorrow).await.unwrap(), completed(1));
}

#[tokio::test]
async fn sites_from_older_versions_do_not_bring_old_entries() {
    let path = std::env::temp_dir().join(format!("backlog-{}.db", std::process::id()));
    let feeds = FakeFeeds::default();
    feeds.set("a", 1..=10);
    let reader = Reader::new(&feeds, SqliteStore::open(&path).unwrap());
    reader.add_site("a", &at("2026-12-21T08:00")).await.unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute("UPDATE sites SET backlog_recorded = 0", [])
        .unwrap();

    feeds.set("a", std::iter::once(99).chain(1..=30));
    let report = reader.refresh(&at("2026-12-22T08:00")).await.unwrap();
    assert_eq!(report, completed(1));
    feeds.set("a", (100..=114).chain(1..=30));
    let report = reader.refresh(&at("2026-12-23T08:00")).await.unwrap();
    assert_eq!(report, completed(15));
    std::fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn old_entries_never_surface_as_news() {
    let feeds = FakeFeeds::default();
    feeds.set("a", 1..=30);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-22T08:00")).await.unwrap();

    let report = reader.refresh(&at("2026-12-23T08:00")).await.unwrap();
    assert_eq!(report, completed(0));
}

#[tokio::test]
async fn daily_limit_is_shared_between_sites() {
    let feeds = FakeFeeds::default();
    let reader = reader(&feeds);
    for site in ["a", "b", "c", "d", "e"] {
        feeds.set(site, []);
        reader
            .add_site(site, &at("2026-12-21T08:00"))
            .await
            .unwrap();
        feeds.set(site, 1..=10);
    }

    let report = reader.refresh(&at("2026-12-22T08:00")).await.unwrap();
    assert_eq!(report, completed(20));
    for site in ["a", "b", "c", "d", "e"] {
        assert_eq!(from(&reader, site), 4);
    }
}

#[tokio::test]
async fn unread_leave_only_when_new_ones_arrive() {
    let feeds = FakeFeeds::default();
    feeds.set("a", [1, 2]);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-22T08:00")).await.unwrap();

    reader.refresh(&at("2026-12-23T08:00")).await.unwrap();
    assert_eq!(titles(&reader), ["a 1", "a 2"]);

    feeds.set("a", [3, 1, 2]);
    reader.refresh(&at("2026-12-24T08:00")).await.unwrap();
    assert_eq!(titles(&reader), ["a 3"]);
}

#[tokio::test]
async fn dismissed_article_does_not_return() {
    let feeds = FakeFeeds::default();
    feeds.set("a", [1, 2]);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-22T08:00")).await.unwrap();
    let dismissed = reader.unread().unwrap()[0].id;
    reader.mark(dismissed, ArticleState::Dismissed).unwrap();

    reader.refresh(&at("2026-12-23T08:00")).await.unwrap();
    assert_eq!(titles(&reader), ["a 2"]);
}

#[tokio::test]
async fn dismissed_article_can_be_restored_to_its_place() {
    let feeds = FakeFeeds::default();
    feeds.set("a", [1, 2, 3]);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-22T08:00")).await.unwrap();
    let ids: Vec<_> = reader.unread().unwrap().iter().map(|a| a.id).collect();
    reader.mark(ids[1], ArticleState::Dismissed).unwrap();
    assert_eq!(titles(&reader), ["a 1", "a 3"]);

    reader.restore(ids[1]).unwrap();
    assert_eq!(titles(&reader), ["a 1", "a 2", "a 3"]);
    assert!(matches!(reader.restore(ids[1]), Err(Error::NotFound)));

    reader.mark(ids[0], ArticleState::Heard).unwrap();
    assert!(matches!(reader.restore(ids[0]), Err(Error::NotFound)));
    assert_eq!(titles(&reader), ["a 2", "a 3"]);
}

#[tokio::test]
async fn notifies_once_per_day() {
    let feeds = FakeFeeds::default();
    feeds.set("a", [1]);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-22T08:00")).await.unwrap();
    feeds.set("a", [2, 1]);

    let morning = at("2026-12-23T08:00");
    reader.refresh(&morning).await.unwrap();
    assert_eq!(reader.pending_notice(&morning).unwrap(), 1);
    reader.confirm_notified(&morning).unwrap();

    feeds.set("a", [3, 2, 1]);
    let afternoon = at("2026-12-23T15:00");
    assert_eq!(reader.refresh(&afternoon).await.unwrap(), completed(1));
    assert_eq!(reader.pending_notice(&afternoon).unwrap(), 0);

    let quiet = at("2026-12-24T08:00");
    reader.refresh(&quiet).await.unwrap();
    assert_eq!(reader.pending_notice(&quiet).unwrap(), 0);
}

#[tokio::test]
async fn failed_notice_is_tried_again_in_a_minute() {
    let feeds = FakeFeeds::default();
    feeds.set("a", []);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-21T08:00")).await.unwrap();
    feeds.set("a", 1..=3);

    let morning = at("2026-12-22T08:00");
    let mut schedule = Schedule::default();
    assert_eq!(reader.refresh(&morning).await.unwrap(), completed(3));
    schedule.record(&morning, CheckOutcome::NoticeFailed);
    assert!(schedule.only_notice_is_missing(&morning));
    assert!(!schedule.is_due(&(morning + TimeDelta::seconds(59)), None));

    let retry = morning + TimeDelta::seconds(60);
    assert!(schedule.is_due(&retry, reader.last_notified_day().unwrap()));
    assert_eq!(reader.refresh(&retry).await.unwrap(), completed(0));
    assert_eq!(reader.pending_notice(&retry).unwrap(), 3);
    let read = reader.unread().unwrap()[0].id;
    reader.mark(read, ArticleState::Opened).unwrap();
    assert_eq!(reader.pending_notice(&retry).unwrap(), 2);

    reader.confirm_notified(&retry).unwrap();
    assert_eq!(reader.pending_notice(&retry).unwrap(), 0);
    assert!(!schedule.only_notice_is_missing(&at("2026-12-23T08:00")));
}

#[tokio::test]
async fn offline_keeps_list_and_hides_error() {
    let feeds = FakeFeeds::default();
    feeds.set("a", [1]);
    let reader = reader(&feeds);
    reader.add_site("a", &at("2026-12-22T08:00")).await.unwrap();
    feeds.fail("a", FeedError::Unreachable);

    let report = reader.refresh(&at("2026-12-23T08:00")).await.unwrap();
    assert_eq!(report.outcome, CheckOutcome::Offline);
    assert_eq!(titles(&reader), ["a 1"]);
    assert_eq!(reader.sites().unwrap()[0].last_error, None);
}

#[tokio::test]
async fn broken_site_does_not_affect_others() {
    let feeds = FakeFeeds::default();
    let reader = reader(&feeds);
    for site in ["a", "b"] {
        feeds.set(site, []);
        reader
            .add_site(site, &at("2026-12-22T08:00"))
            .await
            .unwrap();
    }
    feeds.fail("a", FeedError::Status(500));
    feeds.set("b", [1]);

    let now = at("2026-12-23T08:00");
    assert_eq!(reader.refresh(&now).await.unwrap(), completed(1));
    let sites = reader.sites().unwrap();
    assert_eq!(sites[0].last_error, Some(FeedError::Status(500)));
    assert_eq!(sites[1].last_error, None);

    feeds.set("a", []);
    reader.refresh(&now).await.unwrap();
    assert_eq!(reader.sites().unwrap()[0].last_error, None);
}

#[tokio::test]
async fn duplicate_and_missing_are_rejected() {
    let feeds = FakeFeeds::default();
    feeds.set("a", [1]);
    let reader = reader(&feeds);
    let now = at("2026-12-22T08:00");
    let site = reader.add_site("a", &now).await.unwrap();

    assert!(matches!(
        reader.add_site("a", &now).await,
        Err(Error::DuplicateSite)
    ));
    reader.remove_site(site.id).unwrap();
    assert!(titles(&reader).is_empty());
    assert!(matches!(reader.remove_site(site.id), Err(Error::NotFound)));
    assert!(matches!(
        reader.mark(99, ArticleState::Opened),
        Err(Error::NotFound)
    ));
}

#[test]
fn schedule_covers_boot_offline_quiet_day_and_turnover() {
    let morning = at("2026-12-22T08:00");
    let today = EditionDay::of(&morning);
    let mut schedule = Schedule::default();
    assert!(schedule.is_due(&morning, None));
    assert!(!schedule.is_due(&morning, Some(today)));

    schedule.record(&morning, CheckOutcome::Offline);
    assert!(!schedule.is_due(&(morning + TimeDelta::seconds(59)), None));
    assert!(schedule.is_due(&(morning + TimeDelta::seconds(60)), None));

    schedule.record(&morning, CheckOutcome::Completed);
    assert!(!schedule.is_due(&(morning + TimeDelta::minutes(59)), None));
    assert!(schedule.is_due(&(morning + TimeDelta::minutes(60)), None));

    schedule.record(&at("2026-12-23T04:50"), CheckOutcome::Completed);
    assert!(!schedule.is_due(&at("2026-12-23T04:59"), Some(today)));
    assert!(schedule.is_due(&at("2026-12-23T05:00"), Some(today)));
}

#[test]
fn settings_start_with_defaults_and_change_one_by_one() {
    let feeds = FakeFeeds::default();
    let reader = reader(&feeds);
    let defaults = Settings::default();
    assert_eq!(reader.settings().unwrap(), defaults);

    let update = |patch: SettingsPatch| reader.update_settings(&patch).unwrap();
    update(SettingsPatch {
        theme: Some(Theme::Dark),
        volume: Some(250),
        ..Default::default()
    });
    update(SettingsPatch {
        language: Some(LanguageChoice::English),
        sound: Some(false),
        ..Default::default()
    });
    assert_eq!(
        reader.settings().unwrap(),
        Settings {
            theme: Theme::Dark,
            language: LanguageChoice::English,
            notification: true,
            sound: false,
            volume: 100,
            ..defaults
        }
    );
}

#[test]
fn settings_survive_reopening() {
    let path = std::env::temp_dir().join(format!("settings-{}.db", std::process::id()));
    let feeds = FakeFeeds::default();
    Reader::new(&feeds, SqliteStore::open(&path).unwrap())
        .update_settings(&SettingsPatch {
            notification: Some(false),
            voice_speed: Some(VoiceSpeed::Fast),
            assistant: Some(AssistantChoice::Antigravity),
            ..Default::default()
        })
        .unwrap();
    let reopened = Reader::new(&feeds, SqliteStore::open(&path).unwrap());
    assert!(!reopened.settings().unwrap().notification);
    assert_eq!(reopened.settings().unwrap().voice_speed, VoiceSpeed::Fast);
    assert_eq!(
        reopened.settings().unwrap().assistant,
        AssistantChoice::Antigravity
    );
    std::fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn daily_limit_follows_the_setting() {
    let feeds = FakeFeeds::default();
    let reader = reader(&feeds);
    let now = at("2026-12-22T08:00");
    let limit = |daily_limit| {
        let patch = SettingsPatch {
            daily_limit: Some(daily_limit),
            ..Default::default()
        };
        reader.update_settings(&patch).unwrap();
    };
    for site in ["a", "b", "c", "d"] {
        feeds.set(site, []);
        reader.add_site(site, &now).await.unwrap();
        feeds.set(site, 1..=10);
    }

    limit(10);
    assert_eq!(reader.refresh(&now).await.unwrap(), completed(10));
    limit(30);
    for site in ["a", "b", "c", "d"] {
        feeds.set(site, 1..=20);
    }
    assert_eq!(reader.refresh(&now).await.unwrap(), completed(20));
    limit(10);
    feeds.set("a", 1..=25);
    assert_eq!(reader.refresh(&now).await.unwrap(), completed(0));
    assert_eq!(titles(&reader).len(), 30);
    limit(99);
    assert_eq!(reader.settings().unwrap().daily_limit, 10);
}

#[derive(Default)]
struct FakeTranslator {
    requests: Mutex<Vec<usize>>,
    incomplete: bool,
}

impl Translator for FakeTranslator {
    async fn translate(
        &self,
        titles: &[String],
        language: &str,
    ) -> Result<Vec<String>, ListenError> {
        self.requests.lock().unwrap().push(titles.len());
        let skipped = usize::from(self.incomplete);
        Ok(titles
            .iter()
            .skip(skipped)
            .map(|title| format!("{language} {title}"))
            .collect())
    }
}

#[tokio::test]
async fn titles_are_translated_once_per_language() {
    let feeds = FakeFeeds::default();
    feeds.set("a", 1..=2);
    let reader = reader(&feeds);
    let now = at("2026-12-22T08:00");
    reader.add_site("a", &now).await.unwrap();
    let shown = |language| -> Vec<_> {
        let headlines = reader.headlines(language).unwrap();
        headlines.into_iter().map(|line| line.translation).collect()
    };

    let incomplete = FakeTranslator {
        incomplete: true,
        ..Default::default()
    };
    assert!(reader.translate(&incomplete, "pt-BR").await.is_err());

    let translator = FakeTranslator::default();
    assert_eq!(reader.translate(&translator, "pt-BR").await.unwrap(), 2);
    assert_eq!(reader.translate(&translator, "pt-BR").await.unwrap(), 0);
    feeds.set("a", 1..=3);
    reader.refresh(&now).await.unwrap();
    assert_eq!(reader.translate(&translator, "pt-BR").await.unwrap(), 1);
    assert_eq!(*translator.requests.lock().unwrap(), [2, 1]);

    assert_eq!(shown("pt-BR"), [None, None, None]);
    let patch = SettingsPatch {
        translate_titles: Some(true),
        ..Default::default()
    };
    reader.update_settings(&patch).unwrap();
    assert_eq!(shown("pt-BR")[0].as_deref(), Some("pt-BR a 1"));
    assert_eq!(shown("en"), [None, None, None]);
    assert_eq!(titles(&reader)[0], "a 1");
}
