pub mod matcher;

use crate::prelude::*;
use url::Url;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub(crate) raw: String,
    pub(crate) normalized: String,

    pub(crate) fs: Option<FsInput>,
    pub(crate) url: Option<UrlInput>,
    pub(crate) name: Option<NameInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FsInput {
    pub(crate) path: PathBuf,
    pub(crate) file_name: String,
    pub(crate) file_stem: String,
    pub(crate) extension: String,
    pub(crate) is_dir: bool,
    pub(crate) size: u64,
    pub(crate) mime: String,
    pub(crate) inferred_extension: String,
    pub(crate) is_archive: bool,
    pub(crate) is_executable: bool,
    pub(crate) entries: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UrlInput {
    pub(crate) url: String,
    pub(crate) scheme: String,
    pub(crate) host: String,
    pub(crate) path: String,
    pub(crate) segments: Vec<String>,
    pub(crate) query: String,
    pub(crate) fragment: String,
    pub(crate) file_name: String,
    pub(crate) extension: String,
    pub(crate) status_code: u16,
    pub(crate) content_type: String,
    pub(crate) content_length: u64,
    pub(crate) attachment_file_name: String,
    pub(crate) downloadable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NameInput {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) segments: Vec<String>,
    pub(crate) is_identifier: bool,
}

#[tracing::instrument]
pub async fn get_input_value(input: &str) -> Option<Input> {
    let trimmed = input.trim();
    if trimmed.lines().count() > 1 || trimmed.matches(['"', '\'']).count() > 2 {
        return None;
    }

    let normalized = normalize_input(input);
    if normalized.is_empty() {
        return None;
    }

    let mut result = Input {
        raw: input.to_owned(),
        normalized: normalized.clone(),
        ..Default::default()
    };

    if let Ok(metadata) = tokio::fs::metadata(&normalized).await {
        let path = Path::new(&normalized).components().collect::<PathBuf>();
        let is_dir = metadata.is_dir();

        let mut entries = Vec::new();
        if is_dir && let Ok(mut read_dir) = tokio::fs::read_dir(&path).await {
            while let Ok(Some(entry)) = read_dir.next_entry().await {
                entries.push(entry.file_name().to_string_lossy().into_owned());
                if entries.len() >= 1024 {
                    break;
                }
            }
        }

        let inferred = if is_dir {
            None
        } else {
            infer::get_from_path(&path).ok().flatten()
        };

        result.fs = Some(FsInput {
            file_name: path
                .file_name()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default(),
            file_stem: path
                .file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default(),
            extension: path
                .extension()
                .map(|value| value.to_string_lossy().to_lowercase())
                .unwrap_or_default(),
            is_dir,
            size: if is_dir { 0 } else { metadata.len() },
            mime: inferred
                .map(|kind| kind.mime_type().to_owned())
                .unwrap_or_default(),
            inferred_extension: inferred
                .map(|kind| kind.extension().to_owned())
                .unwrap_or_default(),
            is_archive: inferred
                .is_some_and(|kind| matches!(kind.matcher_type(), infer::MatcherType::Archive)),
            is_executable: inferred
                .is_some_and(|kind| matches!(kind.matcher_type(), infer::MatcherType::App)),
            entries,
            path,
        });
    }

    if let Ok(parsed) = Url::parse(&normalized)
        && matches!(parsed.scheme(), "http" | "https")
    {
        let mut url = parsed;
        let mut status_code = 0;
        let mut content_type = String::new();
        let mut content_length = 0;
        let mut attachment_file_name = String::new();

        if let Ok(response) = reqwest::Client::new().head(url.clone()).send().await {
            status_code = response.status().as_u16();
            url = response.url().clone();
            content_length = response.content_length().unwrap_or_default();
            response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .clone_into(&mut content_type);
            attachment_file_name = response
                .headers()
                .get(reqwest::header::CONTENT_DISPOSITION)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.split("filename=").nth(1))
                .map(|value| {
                    value
                        .split(';')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .trim_matches('"')
                        .to_owned()
                })
                .unwrap_or_default();
        }

        let segments = url
            .path_segments()
            .map(|segments| {
                segments
                    .filter(|segment| !segment.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let file_name = if attachment_file_name.is_empty() {
            segments.last().cloned().unwrap_or_default()
        } else {
            attachment_file_name.clone()
        };

        result.url = Some(UrlInput {
            scheme: url.scheme().to_owned(),
            host: url.host_str().unwrap_or_default().to_owned(),
            path: url.path().to_owned(),
            query: url.query().unwrap_or_default().to_owned(),
            fragment: url.fragment().unwrap_or_default().to_owned(),
            extension: file_name
                .rsplit_once('.')
                .map(|(_, extension)| extension.to_lowercase())
                .unwrap_or_default(),
            downloadable: !attachment_file_name.is_empty()
                || ((200..300).contains(&status_code)
                    && !["text/html", "text/plain", "application/json"]
                        .iter()
                        .any(|kind| content_type.starts_with(kind))),
            url: url.to_string(),
            file_name,
            segments,
            status_code,
            content_type,
            content_length,
            attachment_file_name,
        });
    }

    result.name = parse_name(&normalized);

    Some(result)
}

#[must_use]
pub(crate) fn normalize_input(input: &str) -> String {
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
pub(crate) fn looks_like_web_url(input: &str) -> bool {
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
pub(crate) fn parse_name(input: &str) -> Option<NameInput> {
    let normalized = normalize_input(input);
    if normalized.is_empty() || looks_like_web_url(&normalized) || normalized.contains(['\\', '/'])
    {
        return None;
    }

    let contains_drive_prefix = normalized.len() > 1
        && normalized.as_bytes()[1] == b':'
        && normalized.as_bytes()[0].is_ascii_alphabetic();
    if contains_drive_prefix {
        return None;
    }

    let (rest, version) = match normalized.rsplit_once('@') {
        Some((name, version)) if !name.trim().is_empty() && !version.trim().is_empty() => {
            (name.trim().to_owned(), version.trim().to_owned())
        }
        _ => (normalized, String::new()),
    };

    let name = rest;
    if !name.chars().any(char::is_alphanumeric) {
        return None;
    }

    Some(NameInput {
        is_identifier: version.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        segments: name.split('.').map(str::to_owned).collect(),
        name,
        version,
    })
}
