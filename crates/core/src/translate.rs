use std::future::Future;

use serde::Serialize;

use crate::listen::ListenError;
use crate::model::Article;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Headline {
    #[serde(flatten)]
    pub article: Article,
    pub translation: Option<String>,
}

pub trait Translator: Send + Sync {
    fn translate(
        &self,
        titles: &[String],
        language: &str,
    ) -> impl Future<Output = Result<Vec<String>, ListenError>> + Send;
}
