use crate::prelude::*;
use reqwest::StatusCode;
use url::Url;

#[command(async)]
#[specta]
pub(crate) fn is_file(input: &str) -> Option<PathBuf> {
    let input = Path::new(input);
    if input.is_file() {
        Some(input.components().collect::<PathBuf>())
    } else {
        None
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) enum UrlStatus {
    Valid,
    ValidDownload,
    NotDownloadable,
    NotFound,
    Forbidden,
    Redirected,
    ServerError,
    RequestError(String),
    InvalidUrl(String),
}

#[command(async)]
#[specta]
pub(crate) async fn check_url(url_str: &str) -> Result<(UrlStatus, String)> {
    let url = match Url::parse(url_str) {
        Ok(url) => url,
        Err(e) => return Ok((UrlStatus::InvalidUrl(e.to_string()), url_str.to_string())),
    };

    let client = reqwest::Client::new();

    Ok((
        match client.head(url.clone()).send().await {
            Ok(response) => match response.status() {
                s if s.is_success() => {
                    let content_type = response
                        .headers()
                        .get("content-type")
                        .and_then(|ct| ct.to_str().ok())
                        .unwrap_or("");

                    let content_disposition = response
                        .headers()
                        .get("content-disposition")
                        .and_then(|cd| cd.to_str().ok())
                        .unwrap_or("");

                    if content_disposition.contains("attachment")
                        || content_disposition.contains("filename")
                    {
                        return Ok((UrlStatus::ValidDownload, url.to_string()));
                    }

                    let downloadable_types = [
                        "application/zip",
                        "application/x-zip-compressed",
                        "application/octet-stream",
                        "application/x-msdownload",
                        "application/x-executable",
                        "application/vnd.microsoft.portable-executable",
                    ];

                    for download_type in &downloadable_types {
                        if content_type.contains(download_type) {
                            return Ok((UrlStatus::ValidDownload, url.to_string()));
                        }
                    }

                    if content_type.starts_with("text/html")
                        || content_type.starts_with("text/plain")
                    {
                        UrlStatus::NotDownloadable
                    } else {
                        UrlStatus::ValidDownload
                    }
                }
                s if s.is_redirection() => UrlStatus::Redirected,
                StatusCode::NOT_FOUND => UrlStatus::NotFound,
                StatusCode::FORBIDDEN => UrlStatus::Forbidden,
                s if s.is_server_error() => UrlStatus::ServerError,
                _ => UrlStatus::RequestError(response.error_for_status().unwrap_err().to_string()),
            },
            Err(e) => UrlStatus::RequestError(e.to_string()),
        },
        url.to_string(),
    ))
}
