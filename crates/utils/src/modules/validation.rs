use reqwest::StatusCode;
use url::Url;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Download failed")]
    Download(#[source] anyhow::Error),
}

pub type ValidationResult<T> = Result<T, ValidationError>;

#[must_use]
pub fn is_file(input: &str) -> Option<PathBuf> {
    let input = Path::new(input);
    if input.is_file() {
        Some(input.components().collect::<PathBuf>())
    } else {
        None
    }
}

#[must_use]
pub fn is_folder(input: &str) -> Option<PathBuf> {
    let input = Path::new(input);
    if input.is_dir() {
        Some(input.components().collect::<PathBuf>())
    } else {
        None
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub enum UrlStatus {
    Valid(String),
    NotDownloadable,
    NotFound,
    Forbidden,
    Redirected,
    ServerError,
    RequestError(String),
    InvalidUrl(String),
}

pub async fn check_url(url_str: &str) -> ValidationResult<UrlStatus> {
    let url = match Url::parse(url_str) {
        Ok(url) => url,
        Err(e) => return Ok(UrlStatus::InvalidUrl(e.to_string())),
    };

    let client = reqwest::Client::new();

    Ok(match client.head(url.clone()).send().await {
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
                    return Ok(UrlStatus::Valid(url.to_string()));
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
                        return Ok(UrlStatus::Valid(url.to_string()));
                    }
                }

                if content_type.starts_with("text/html") || content_type.starts_with("text/plain") {
                    UrlStatus::NotDownloadable
                } else {
                    UrlStatus::Valid(url.to_string())
                }
            }
            s if s.is_redirection() => UrlStatus::Redirected,
            StatusCode::NOT_FOUND => UrlStatus::NotFound,
            StatusCode::FORBIDDEN => UrlStatus::Forbidden,
            s if s.is_server_error() => UrlStatus::ServerError,
            _ => {
                let err_msg = response
                    .error_for_status()
                    .err()
                    .map_or_else(|| "Request error".to_string(), |e| e.to_string());
                UrlStatus::RequestError(err_msg)
            }
        },
        Err(e) => UrlStatus::RequestError(e.to_string()),
    })
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
pub struct SourceConfig {
    pub exe_path: Option<PathBuf>,
    pub path_entries: Vec<PathBuf>,
    pub path: PathBuf,
}

impl SourceConfig {
    #[must_use]
    pub fn from(path: PathBuf) -> Self {
        Self {
            exe_path: None,
            path_entries: Vec::new(),
            path,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub enum InstallSource {
    Executable(PathBuf),
    Archive(SourceConfig),
    Folder(SourceConfig),
}

impl Default for InstallSource {
    fn default() -> Self {
        Self::Executable(PathBuf::new())
    }
}

pub async fn infer_source(
    input: &str,
    tx: &OptionalSender<crate::download::DownloadProgress>,
) -> ValidationResult<Option<(InstallSource, Option<String>)>> {
    let mut input = input.to_string();

    let mut url = None;
    let mut downloaded_path = None;
    if let Ok(status) = check_url(&input).await
        && let UrlStatus::Valid(valid_url) = status
    {
        downloaded_path = Some(
            crate::download::from_url(&valid_url, tx)
                .await
                .map_err(|e| ValidationError::Download(e.into()))?,
        );
        url = Some(valid_url);
    }

    if let Some(downloaded_path) = downloaded_path {
        input = downloaded_path.to_string_lossy().to_string();
    }

    if let Some(path) = is_file(&input)
        && let Some(source) = classify_file(path)
    {
        return Ok(Some((source, url)));
    }

    if let Some(path) = is_folder(&input) {
        return Ok(Some((InstallSource::Folder(SourceConfig::from(path)), url)));
    }

    Ok(None)
}

fn is_executable_extension(ext: &str) -> bool {
    matches!(
        ext,
        "exe" | "msi" | "bat" | "cmd" | "ps1" | "vbs" | "wsf" | "com" | "scr"
    )
}

fn is_archive_extension(ext: &str) -> bool {
    matches!(
        ext,
        "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "tar.gz" | "tar.bz2" | "tar.xz"
    )
}

#[must_use]
pub fn classify_file(path: PathBuf) -> Option<InstallSource> {
    let ext = path.extension().and_then(|e| e.to_str())?;
    let ext_lower = ext.to_lowercase();

    if is_executable_extension(&ext_lower) {
        Some(InstallSource::Executable(path))
    } else if is_archive_extension(&ext_lower) {
        Some(InstallSource::Archive(SourceConfig::from(path)))
    } else {
        None
    }
}
