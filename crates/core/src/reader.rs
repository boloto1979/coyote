use std::collections::HashMap;

use chrono::{DateTime, TimeZone};
use futures::future::join_all;
use futures::lock::Mutex;

use crate::day::EditionDay;
use crate::edition::{self, MAX_PER_SITE};
use crate::error::{Error, StoreError};
use crate::listen::ListenError;
use crate::model::{Article, ArticleState, FeedEntry, NewArticle, Site};
use crate::ports::{FeedSource, Repository};
use crate::schedule::CheckOutcome;
use crate::settings::{Settings, SettingsPatch};
use crate::translate::{Headline, Translator};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefreshReport {
    pub outcome: CheckOutcome,
    pub added: usize,
}

pub struct Reader<F, R> {
    feeds: F,
    repository: R,
    publishing: Mutex<()>,
    translating: Mutex<()>,
}

impl<F: FeedSource, R: Repository> Reader<F, R> {
    pub fn new(feeds: F, repository: R) -> Self {
        Self {
            feeds,
            repository,
            publishing: Mutex::new(()),
            translating: Mutex::new(()),
        }
    }

    pub fn sites(&self) -> Result<Vec<Site>, Error> {
        Ok(self.repository.sites()?)
    }

    pub fn unread(&self) -> Result<Vec<Article>, Error> {
        Ok(self.repository.unread()?)
    }

    pub fn headlines(&self, language: &str) -> Result<Vec<Headline>, Error> {
        let mut translations = if self.repository.settings()?.translate_titles {
            self.repository.translations(language)?
        } else {
            HashMap::new()
        };
        let headlines = self.unread()?.into_iter().map(|article| Headline {
            translation: translations.remove(&article.id),
            article,
        });
        Ok(headlines.collect())
    }

    pub async fn translate(
        &self,
        translator: &impl Translator,
        language: &str,
    ) -> Result<usize, Error> {
        let _guard = self.translating.lock().await;
        let (ids, titles): (Vec<_>, Vec<_>) =
            self.repository.untranslated(language)?.into_iter().unzip();
        if titles.is_empty() {
            return Ok(0);
        }
        let translated = translator.translate(&titles, language).await?;
        if translated.len() != ids.len() {
            return Err(ListenError::NarratorFailed("wrong number of titles".into()).into());
        }
        let translated: Vec<_> = ids.into_iter().zip(translated).collect();
        self.repository.save_translations(language, &translated)?;
        Ok(translated.len())
    }

    pub fn article(&self, id: i64) -> Result<Article, Error> {
        self.repository.article(id)?.ok_or(Error::NotFound)
    }

    pub async fn add_site<Tz: TimeZone>(
        &self,
        address: &str,
        now: &DateTime<Tz>,
    ) -> Result<Site, Error> {
        let day = EditionDay::of(now);
        let feed = self.feeds.discover(address).await?;
        let _guard = self.publishing.lock().await;
        let site = self
            .repository
            .insert_site(&feed.site)?
            .ok_or(Error::DuplicateSite)?;
        self.publish(day, vec![(site.id, feed.entries)])?;
        Ok(site)
    }

    pub fn remove_site(&self, id: i64) -> Result<(), Error> {
        found(self.repository.remove_site(id)?)
    }

    pub fn mark(&self, id: i64, state: ArticleState) -> Result<(), Error> {
        found(self.repository.set_article_state(id, state)?)
    }

    pub async fn refresh<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Result<RefreshReport, Error> {
        let _guard = self.publishing.lock().await;
        let day = EditionDay::of(now);
        let sites = self.repository.sites()?;
        let results = join_all(sites.iter().map(|site| self.feeds.fetch(&site.feed_url))).await;

        let offline = !results.is_empty()
            && results
                .iter()
                .all(|result| result.as_ref().is_err_and(|error| error.is_connectivity()));
        if offline {
            return Ok(RefreshReport {
                outcome: CheckOutcome::Offline,
                added: 0,
            });
        }

        let mut fetched = Vec::new();
        for (site, result) in sites.iter().zip(results) {
            self.repository
                .set_site_error(site.id, result.as_ref().err())?;
            if let Ok(feed) = result {
                fetched.push((site.id, feed.entries));
            }
        }

        Ok(RefreshReport {
            outcome: CheckOutcome::Completed,
            added: self.publish(day, fetched)?,
        })
    }

    pub fn last_notified_day(&self) -> Result<Option<EditionDay>, Error> {
        Ok(self.repository.last_notified_day()?)
    }

    pub fn should_notify<Tz: TimeZone>(
        &self,
        report: &RefreshReport,
        now: &DateTime<Tz>,
    ) -> Result<bool, Error> {
        Ok(report.added > 0 && self.last_notified_day()? != Some(EditionDay::of(now)))
    }

    pub fn confirm_notified<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Result<(), Error> {
        Ok(self.repository.set_last_notified_day(EditionDay::of(now))?)
    }

    pub fn settings(&self) -> Result<Settings, Error> {
        Ok(self.repository.settings()?)
    }

    pub fn update_settings(&self, patch: &SettingsPatch) -> Result<(), Error> {
        Ok(self.repository.update_settings(patch)?)
    }

    fn publish(
        &self,
        day: EditionDay,
        fetched: Vec<(i64, Vec<FeedEntry>)>,
    ) -> Result<usize, StoreError> {
        let mut candidates = Vec::with_capacity(fetched.len());
        for (site_id, entries) in fetched {
            let mut unseen: Vec<NewArticle> = Vec::new();
            for entry in entries.into_iter().take(MAX_PER_SITE) {
                let repeated = unseen.iter().any(|article| article.entry.key == entry.key);
                if !repeated && !self.repository.is_known(site_id, &entry.key)? {
                    unseen.push(NewArticle { site_id, entry });
                }
            }
            candidates.push(unseen);
        }

        let limit = usize::from(self.repository.settings()?.daily_limit);
        let selected = edition::select(candidates, &self.repository.count_on(day)?, limit);
        if !selected.is_empty() {
            self.repository.publish(day, &selected)?;
        }
        Ok(selected.len())
    }
}

fn found(exists: bool) -> Result<(), Error> {
    if exists { Ok(()) } else { Err(Error::NotFound) }
}
