use crate::{core::utils::download_file, prelude::*};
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

#[command(async)]
#[specta]
pub(crate) fn is_folder(input: &str) -> Option<PathBuf> {
    let input = Path::new(input);
    if input.is_dir() {
        Some(input.components().collect::<PathBuf>())
    } else {
        None
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) enum UrlStatus {
    Valid(String),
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
pub(crate) async fn check_url(url_str: &str) -> Result<UrlStatus> {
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
            _ => UrlStatus::RequestError(response.error_for_status().unwrap_err().to_string()),
        },
        Err(e) => UrlStatus::RequestError(e.to_string()),
    })
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
pub(crate) struct SourceConfig {
    pub(crate) exe_path: Option<PathBuf>,
    pub(crate) path_entries: Vec<PathBuf>,
    pub(crate) path: PathBuf,
}

impl SourceConfig {
    pub(crate) fn from(path: PathBuf) -> Self {
        Self {
            exe_path: None,
            path_entries: Vec::new(),
            path,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) enum InstallSource {
    Executable(PathBuf),
    Archive(SourceConfig),
    Folder(SourceConfig),
}

impl Default for InstallSource {
    fn default() -> Self {
        Self::Executable(PathBuf::new())
    }
}

#[command(async)]
#[specta]
pub(crate) async fn infer_source(
    input: &str,
    app_handle: AppHandle,
) -> Result<Option<(InstallSource, Option<String>)>> {
    let mut input = input.to_string();

    let mut url = None;
    let mut downloaded_path = None;
    if let Ok(status) = check_url(&input).await {
        if let UrlStatus::Valid(valid_url) = status {
            downloaded_path = Some(download_file(&valid_url, app_handle).await?);
            url = Some(valid_url);
        }
    }

    if let Some(downloaded_path) = downloaded_path {
        input = downloaded_path.to_string_lossy().to_string();
    }

    if let Some(path) = is_file(&input) {
        if let Some(source) = classify_file(path) {
            return Ok(Some((source, url)));
        }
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

pub(crate) fn classify_file(path: PathBuf) -> Option<InstallSource> {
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
