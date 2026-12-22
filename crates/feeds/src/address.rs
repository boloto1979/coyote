use app_core::FeedError;
use url::Url;

pub fn normalize(address: &str) -> Result<Url, FeedError> {
    let address = address.trim();
    let complete = if address.contains("://") {
        address.to_owned()
    } else {
        format!("https://{address}")
    };
    Url::parse(&complete)
        .ok()
        .filter(is_web)
        .ok_or(FeedError::InvalidAddress)
}

pub fn is_web(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && url.has_host()
}
