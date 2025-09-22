use crate::prelude::*;
use reqwest::StatusCode;
use url::Url;

#[command(async)]
#[specta]
pub(crate) fn is_file(input: &str) -> bool {
    Path::new(input).is_file()
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) enum UrlStatus {
    Valid,
    NotFound,
    Forbidden,
    Redirected,
    ServerError,
    RequestError(String),
    InvalidUrl(String),
}

#[command(async)]
#[specta]
pub(crate) async fn check_url(url_str: &str) -> Result<UrlStatus> {
    let url = match Url::parse(url_str) {
        Ok(url) => url,
        Err(e) => return Ok(UrlStatus::InvalidUrl(e.to_string())),
    };

    let client = reqwest::Client::new();

    Ok(match client.head(url).send().await {
        Ok(response) => match response.status() {
            s if s.is_success() => UrlStatus::Valid,
            s if s.is_redirection() => UrlStatus::Redirected,
            StatusCode::NOT_FOUND => UrlStatus::NotFound,
            StatusCode::FORBIDDEN => UrlStatus::Forbidden,
            s if s.is_server_error() => UrlStatus::ServerError,
            _ => UrlStatus::RequestError(response.error_for_status().unwrap_err().to_string()),
        },
        Err(e) => UrlStatus::RequestError(e.to_string()),
    })
}
