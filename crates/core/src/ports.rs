use std::collections::HashMap;
use std::future::Future;

use crate::day::EditionDay;
use crate::error::{FeedError, StoreError};
use crate::model::{Article, ArticleState, FetchedFeed, NewArticle, NewSite, Site};
use crate::settings::{Settings, SettingsPatch};

pub trait FeedSource: Send + Sync {
    fn discover(
        &self,
        address: &str,
    ) -> impl Future<Output = Result<FetchedFeed, FeedError>> + Send;

    fn fetch(&self, feed_url: &str) -> impl Future<Output = Result<FetchedFeed, FeedError>> + Send;
}

pub trait Repository: Send + Sync {
    fn sites(&self) -> Result<Vec<Site>, StoreError>;
    fn insert_site(&self, site: &NewSite) -> Result<Option<Site>, StoreError>;
    fn remove_site(&self, id: i64) -> Result<bool, StoreError>;
    fn set_site_error(&self, id: i64, error: Option<&FeedError>) -> Result<(), StoreError>;

    fn is_known(&self, site_id: i64, key: &str) -> Result<bool, StoreError>;
    fn count_on(&self, day: EditionDay) -> Result<Vec<(i64, usize)>, StoreError>;
    fn unread_on(&self, day: EditionDay) -> Result<usize, StoreError>;
    fn publish(
        &self,
        day: EditionDay,
        chosen: &[NewArticle],
        leftover: &[NewArticle],
    ) -> Result<(), StoreError>;
    fn sites_without_backlog(&self) -> Result<Vec<i64>, StoreError>;
    fn confirm_backlog(&self, site_id: i64) -> Result<(), StoreError>;
    fn unread(&self) -> Result<Vec<Article>, StoreError>;
    fn article(&self, id: i64) -> Result<Option<Article>, StoreError>;
    fn set_article_state(&self, id: i64, state: ArticleState) -> Result<bool, StoreError>;
    fn restore_dismissed(&self, id: i64) -> Result<bool, StoreError>;

    fn untranslated(&self, language: &str) -> Result<Vec<(i64, String)>, StoreError>;
    fn translations(&self, language: &str) -> Result<HashMap<i64, String>, StoreError>;
    fn save_translations(&self, language: &str, titles: &[(i64, String)])
    -> Result<(), StoreError>;

    fn last_notified_day(&self) -> Result<Option<EditionDay>, StoreError>;
    fn set_last_notified_day(&self, day: EditionDay) -> Result<(), StoreError>;
    fn settings(&self) -> Result<Settings, StoreError>;
    fn update_settings(&self, patch: &SettingsPatch) -> Result<(), StoreError>;
}
