use crate::prelude::*;
use reqwest::StatusCode;
use url::Url;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct Inputs {
    pub(crate) file: Option<FileInput>,
    pub(crate) dir: Option<DirInput>,
    pub(crate) archive: Option<ArchiveInput>,
    pub(crate) url: Option<UrlInput>,

    pub(crate) string: Option<StringInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FileInput {
    pub(crate) extensions: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirInput {}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveInput {}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UrlInput {}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StringInput {}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum InputValue {
    File(FileInputValue),
    Dir(DirInputValue),
    Archive(ArchiveInputValue),
    Url(UrlInputValue),

    String(StringInputValue),
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileInputValue {
    pub(crate) path: String,
    pub(crate) parent_path: String,
    pub(crate) name: String,
    pub(crate) extension: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveInputValue {
    pub(crate) path: String,
    pub(crate) parent_path: String,
    pub(crate) name: String,
    pub(crate) password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DirInputValue {
    pub(crate) path: String,
    pub(crate) parent_path: String,
    pub(crate) name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UrlInputValue {
    pub(crate) url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StringInputValue {
    pub(crate) value: String,
}

pub async fn get_input_value(input: &str) -> Option<InputValue> {
    fn is_archive_extension(extension: &str) -> bool {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "tgz" | "tbz2" | "txz"
        )
    }

    let normalized = normalize_input(input);
    if normalized.is_empty() {
        return None;
    }

    if let Some(path) = {
        let input: &str = &normalized;
        let normalized = normalize_input(input);
        let input = Path::new(&normalized);
        if input.is_file() {
            Some(input.components().collect::<PathBuf>())
        } else {
            None
        }
    } {
        let path_text = {
            let path: &Path = &path;
            path.to_string_lossy().into_owned()
        };
        let parent_path = {
            let path: &Path = &path;
            path.parent()
                .map(|path| path.to_string_lossy().into_owned())
        }?;
        let name = {
            let path: &Path = &path;
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        }?;
        let extension = {
            let path: &Path = &path;
            path.extension()
                .map(|ext| ext.to_string_lossy().into_owned())
        }?;

        if is_archive_extension(&extension) {
            return Some(InputValue::Archive(ArchiveInputValue {
                path: path_text,
                parent_path,
                name,
                password: None,
            }));
        }

        return Some(InputValue::File(FileInputValue {
            path: path_text,
            parent_path,
            name,
            extension,
        }));
    }

    if let Some(path) = {
        let input: &str = &normalized;
        let normalized = normalize_input(input);
        let input = Path::new(&normalized);
        if input.is_dir() {
            Some(input.components().collect::<PathBuf>())
        } else {
            None
        }
    } {
        let path_text = {
            let path: &Path = &path;
            path.to_string_lossy().into_owned()
        };
        let parent_path = {
            let path: &Path = &path;
            path.parent()
                .map(|path| path.to_string_lossy().into_owned())
        }?;
        let name = {
            let path: &Path = &path;
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        }?;

        return Some(InputValue::Dir(DirInputValue {
            path: path_text,
            parent_path,
            name,
        }));
    }

    if looks_like_web_url(&normalized) {
        let url_status = check_url(&normalized).await.ok()?;
        let url = if let UrlStatus::Valid(valid_url) = url_status {
            valid_url
        } else {
            normalized.clone()
        };
        return Some(InputValue::Url(UrlInputValue { url }));
    }

    None
}

#[must_use]
pub fn normalize_input(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.len() >= 2 {
        let bytes = trimmed.as_bytes();
        let starts_with_quote = bytes[0] == b'"' || bytes[0] == b'\'';
        let ends_with_quote = bytes[trimmed.len() - 1] == b'"' || bytes[trimmed.len() - 1] == b'\'';
        if starts_with_quote && ends_with_quote {
            return trimmed[1..trimmed.len() - 1].trim().to_owned();
        }
    }
    trimmed.to_owned()
}

#[must_use]
pub fn looks_like_web_url(input: &str) -> bool {
    let normalized = normalize_input(input);
    if normalized.is_empty() {
        return false;
    }

    match Url::parse(&normalized) {
        Ok(url) => matches!(url.scheme(), "http" | "https"),
        Err(_) => false,
    }
}

#[must_use]
pub fn parse_name(input: &str) -> Option<(String, Option<String>)> {
    let normalized = normalize_input(input);
    if normalized.is_empty() || looks_like_web_url(&normalized) {
        return None;
    }

    if normalized.contains(['\\', '/']) {
        return None;
    }

    let contains_drive_prefix = normalized.len() > 1
        && normalized.as_bytes()[1] == b':'
        && normalized.as_bytes()[0].is_ascii_alphabetic();
    if contains_drive_prefix {
        return None;
    }

    if let Some((name, version)) = normalized.rsplit_once('@') {
        let name = name.trim();
        let version = version.trim();
        if !name.is_empty() && !version.is_empty() {
            return Some((name.to_owned(), Some(version.to_owned())));
        }
    }

    if normalized.chars().any(char::is_alphanumeric) {
        return Some((normalized, None));
    }

    None
}

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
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

#[tracing::instrument(err)]
pub async fn check_url(url_str: &str) -> Result<UrlStatus> {
    let normalized = normalize_input(url_str);
    let url = match Url::parse(&normalized) {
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
