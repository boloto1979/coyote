mod settings;

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use app_core::{
    Article, ArticleState, EditionDay, FeedError, NewArticle, NewSite, Repository, Settings,
    SettingsPatch, Site, StoreError,
};
use chrono::DateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_initial.sql"),
    include_str!("../migrations/002_translations.sql"),
    include_str!("../migrations/003_backlog.sql"),
];
const LAST_NOTIFIED_DAY: &str = "last_notified_day";
const ARTICLE_COLUMNS: &str = "articles.id, articles.site_id, sites.name, sites.icon_url, \
     articles.title, articles.link, articles.published_at";

pub struct SqliteStore {
    connection: Mutex<Connection>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(failure)?;
        }
        Self::prepare(Connection::open(path).map_err(failure)?)
    }

    pub fn in_memory() -> Result<Self, StoreError> {
        Self::prepare(Connection::open_in_memory().map_err(failure)?)
    }

    fn prepare(mut connection: Connection) -> Result<Self, StoreError> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(failure)?;
        connection
            .pragma_update(None, "foreign_keys", true)
            .map_err(failure)?;
        migrate(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.connection()
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(failure)
    }
}

impl Repository for SqliteStore {
    fn sites(&self) -> Result<Vec<Site>, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare("SELECT id, name, feed_url, icon_url, last_error FROM sites ORDER BY id")
            .map_err(failure)?;
        let rows = statement.query_map([], read_site).map_err(failure)?;
        rows.collect::<Result<_, _>>().map_err(failure)
    }

    fn insert_site(&self, site: &NewSite) -> Result<Option<Site>, StoreError> {
        self.connection()
            .query_row(
                "INSERT INTO sites (name, feed_url, icon_url) VALUES (?1, ?2, ?3)
                 ON CONFLICT (feed_url) DO NOTHING
                 RETURNING id, name, feed_url, icon_url, last_error",
                params![site.name, site.feed_url, site.icon_url],
                read_site,
            )
            .optional()
            .map_err(failure)
    }

    fn remove_site(&self, id: i64) -> Result<bool, StoreError> {
        self.connection()
            .execute("DELETE FROM sites WHERE id = ?1", [id])
            .map(|count| count > 0)
            .map_err(failure)
    }

    fn set_site_error(&self, id: i64, error: Option<&FeedError>) -> Result<(), StoreError> {
        self.connection()
            .execute(
                "UPDATE sites SET last_error = ?2 WHERE id = ?1",
                params![id, error.map(FeedError::to_code)],
            )
            .map(drop)
            .map_err(failure)
    }

    fn is_known(&self, site_id: i64, key: &str) -> Result<bool, StoreError> {
        self.connection()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM articles WHERE site_id = ?1 AND entry_key = ?2)",
                params![site_id, key],
                |row| row.get(0),
            )
            .map_err(failure)
    }

    fn count_on(&self, day: EditionDay) -> Result<Vec<(i64, usize)>, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(
                "SELECT site_id, COUNT(*) FROM articles
                 WHERE edition_day = ?1 AND state <> 'archived' GROUP BY site_id",
            )
            .map_err(failure)?;
        let rows = statement
            .query_map([day.to_string()], |row| {
                Ok((row.get(0)?, row.get::<_, u32>(1)? as usize))
            })
            .map_err(failure)?;
        rows.collect::<Result<_, _>>().map_err(failure)
    }

    fn unread_on(&self, day: EditionDay) -> Result<usize, StoreError> {
        self.connection()
            .query_row(
                "SELECT COUNT(*) FROM articles WHERE state = 'new' AND edition_day = ?1",
                [day.to_string()],
                |row| row.get::<_, u32>(0),
            )
            .map(|count| count as usize)
            .map_err(failure)
    }

    fn sites_without_backlog(&self) -> Result<Vec<i64>, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare("SELECT id FROM sites WHERE backlog_recorded = 0")
            .map_err(failure)?;
        let rows = statement.query_map([], |row| row.get(0)).map_err(failure)?;
        rows.collect::<Result<_, _>>().map_err(failure)
    }

    fn confirm_backlog(&self, site_id: i64) -> Result<(), StoreError> {
        self.connection()
            .execute(
                "UPDATE sites SET backlog_recorded = 1 WHERE id = ?1",
                [site_id],
            )
            .map(drop)
            .map_err(failure)
    }

    fn publish(
        &self,
        day: EditionDay,
        chosen: &[NewArticle],
        leftover: &[NewArticle],
    ) -> Result<(), StoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction().map_err(failure)?;
        if !chosen.is_empty() {
            transaction
                .execute(
                    "UPDATE articles SET state = 'archived'
                     WHERE state = 'new' AND edition_day <> ?1",
                    [day.to_string()],
                )
                .map_err(failure)?;
        }
        for (articles, state) in [
            (chosen, ArticleState::New),
            (leftover, ArticleState::Archived),
        ] {
            for article in articles {
                insert_article(&transaction, day, article, state)?;
            }
        }
        transaction.commit().map_err(failure)
    }

    fn unread(&self) -> Result<Vec<Article>, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(&format!(
                "SELECT {ARTICLE_COLUMNS} FROM articles JOIN sites ON sites.id = articles.site_id
                 WHERE articles.state = 'new' ORDER BY articles.id"
            ))
            .map_err(failure)?;
        let rows = statement.query_map([], read_article).map_err(failure)?;
        rows.collect::<Result<_, _>>().map_err(failure)
    }

    fn article(&self, id: i64) -> Result<Option<Article>, StoreError> {
        self.connection()
            .query_row(
                &format!(
                    "SELECT {ARTICLE_COLUMNS} FROM articles
                     JOIN sites ON sites.id = articles.site_id WHERE articles.id = ?1"
                ),
                [id],
                read_article,
            )
            .optional()
            .map_err(failure)
    }

    fn set_article_state(&self, id: i64, state: ArticleState) -> Result<bool, StoreError> {
        self.connection()
            .execute(
                "UPDATE articles SET state = ?2 WHERE id = ?1",
                params![id, state.as_str()],
            )
            .map(|count| count > 0)
            .map_err(failure)
    }

    fn restore_dismissed(&self, id: i64) -> Result<bool, StoreError> {
        self.connection()
            .execute(
                "UPDATE articles SET state = 'new' WHERE id = ?1 AND state = 'dismissed'",
                [id],
            )
            .map(|count| count > 0)
            .map_err(failure)
    }

    fn untranslated(&self, language: &str) -> Result<Vec<(i64, String)>, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(
                "SELECT id, title FROM articles
                 WHERE state = 'new' AND NOT EXISTS (
                     SELECT 1 FROM translations WHERE article_id = articles.id AND language = ?1
                 )
                 ORDER BY id",
            )
            .map_err(failure)?;
        let rows = statement
            .query_map([language], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(failure)?;
        rows.collect::<Result<_, _>>().map_err(failure)
    }

    fn translations(&self, language: &str) -> Result<HashMap<i64, String>, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(
                "SELECT translations.article_id, translations.title FROM translations
                 JOIN articles ON articles.id = translations.article_id
                 WHERE translations.language = ?1 AND articles.state = 'new'",
            )
            .map_err(failure)?;
        let rows = statement
            .query_map([language], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(failure)?;
        rows.collect::<Result<_, _>>().map_err(failure)
    }

    fn save_translations(
        &self,
        language: &str,
        titles: &[(i64, String)],
    ) -> Result<(), StoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction().map_err(failure)?;
        for (id, title) in titles {
            transaction
                .execute(
                    "INSERT OR REPLACE INTO translations (article_id, language, title)
                     SELECT id, ?2, ?3 FROM articles WHERE id = ?1",
                    params![id, language, title],
                )
                .map_err(failure)?;
        }
        transaction.commit().map_err(failure)
    }

    fn last_notified_day(&self) -> Result<Option<EditionDay>, StoreError> {
        self.setting(LAST_NOTIFIED_DAY)?
            .map(|day| day.parse().map_err(failure))
            .transpose()
    }

    fn set_last_notified_day(&self, day: EditionDay) -> Result<(), StoreError> {
        write_setting(&self.connection(), LAST_NOTIFIED_DAY, &day.to_string())
    }

    fn settings(&self) -> Result<Settings, StoreError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare("SELECT key, value FROM settings")
            .map_err(failure)?;
        let values = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(failure)?
            .collect::<Result<_, _>>()
            .map_err(failure)?;
        Ok(settings::read(&values))
    }

    fn update_settings(&self, patch: &SettingsPatch) -> Result<(), StoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction().map_err(failure)?;
        for (key, value) in settings::changes(patch) {
            write_setting(&transaction, key, &value)?;
        }
        transaction.commit().map_err(failure)
    }
}

fn insert_article(
    connection: &Connection,
    day: EditionDay,
    NewArticle { site_id, entry }: &NewArticle,
    state: ArticleState,
) -> Result<(), StoreError> {
    connection
        .execute(
            "INSERT INTO articles
                 (site_id, entry_key, title, link, published_at, edition_day, state)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (site_id, entry_key) DO NOTHING",
            params![
                site_id,
                entry.key,
                entry.title,
                entry.link,
                entry.published_at.map(|date| date.timestamp()),
                day.to_string(),
                state.as_str(),
            ],
        )
        .map(drop)
        .map_err(failure)
}

fn write_setting(connection: &Connection, key: &str, value: &str) -> Result<(), StoreError> {
    connection
        .execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [key, value],
        )
        .map(drop)
        .map_err(failure)
}

fn migrate(connection: &mut Connection) -> Result<(), StoreError> {
    let transaction = connection
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(failure)?;
    let applied: u32 = transaction
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(failure)?;
    if applied as usize > MIGRATIONS.len() {
        return Err(StoreError("database created by a newer version".into()));
    }
    for migration in &MIGRATIONS[applied as usize..] {
        transaction.execute_batch(migration).map_err(failure)?;
    }
    transaction
        .pragma_update(None, "user_version", MIGRATIONS.len() as u32)
        .map_err(failure)?;
    transaction.commit().map_err(failure)
}

fn read_site(row: &Row<'_>) -> rusqlite::Result<Site> {
    Ok(Site {
        id: row.get(0)?,
        name: row.get(1)?,
        feed_url: row.get(2)?,
        icon_url: row.get(3)?,
        last_error: row
            .get::<_, Option<String>>(4)?
            .and_then(|code| FeedError::from_code(&code)),
    })
}

fn read_article(row: &Row<'_>) -> rusqlite::Result<Article> {
    Ok(Article {
        id: row.get(0)?,
        site_id: row.get(1)?,
        site_name: row.get(2)?,
        site_icon_url: row.get(3)?,
        title: row.get(4)?,
        link: row.get(5)?,
        published_at: row
            .get::<_, Option<i64>>(6)?
            .and_then(|seconds| DateTime::from_timestamp(seconds, 0)),
    })
}

fn failure(error: impl std::error::Error + Send + Sync + 'static) -> StoreError {
    StoreError(Box::new(error))
}
