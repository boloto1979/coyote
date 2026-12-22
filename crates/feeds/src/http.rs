use std::time::Duration;

use app_core::FeedError;
use reqwest::Client;
use url::Url;

const USER_AGENT: &str = "Mozilla/5.0 (compatible; FeedReader/1.0)";

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub timeout: Duration,
    pub max_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(20),
            max_bytes: 5 * 1024 * 1024,
        }
    }
}

pub struct Document {
    pub url: Url,
    pub body: Vec<u8>,
}

pub struct Http {
    client: Client,
    max_bytes: usize,
}

impl Http {
    pub fn new(limits: Limits) -> Result<Self, FeedError> {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(limits.timeout)
            .build()
            .map_err(classify)?;
        Ok(Self {
            client,
            max_bytes: limits.max_bytes,
        })
    }

    pub async fn get(&self, url: Url) -> Result<Document, FeedError> {
        let mut response = self.client.get(url).send().await.map_err(classify)?;
        if !response.status().is_success() {
            return Err(FeedError::Status(response.status().as_u16()));
        }

        let url = response.url().clone();
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(classify)? {
            if body.len() + chunk.len() > self.max_bytes {
                return Err(FeedError::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(Document { url, body })
    }
}

fn classify(error: reqwest::Error) -> FeedError {
    if error.is_timeout() {
        FeedError::Timeout
    } else {
        FeedError::Unreachable
    }
}
