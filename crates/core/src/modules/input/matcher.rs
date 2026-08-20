use crate::{input::Input, prelude::*};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::use_self)]
pub enum Match {
    All(Vec<Match>),
    Any(Vec<Match>),
    Not(Box<Match>),
    Raw(Text),
    Normalized(Text),
    HasFs,
    HasUrl,
    HasName,
    Fs(FsMatch),
    Url(UrlMatch),
    Name(NameMatch),
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum FsMatch {
    Path(Text),
    FileName(Text),
    FileStem(Text),
    Extension(Text),
    IsDir,
    Size(Number),
    Mime(Text),
    InferredExtension(Text),
    IsArchive,
    IsExecutable,
    Entry(Text),
    EntryCount(Number),
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum UrlMatch {
    Url(Text),
    Scheme(Text),
    Host(Text),
    Path(Text),
    Segment(Text),
    Query(Text),
    Fragment(Text),
    FileName(Text),
    Extension(Text),
    StatusCode(Number),
    ContentType(Text),
    ContentLength(Number),
    AttachmentFileName(Text),
    Downloadable,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum NameMatch {
    Name(Text),
    Version(Text),
    Segment(Text),
    IsIdentifier,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Text {
    Empty,
    Equals(Vec<String>),
    Contains(Vec<String>),
    StartsWith(Vec<String>),
    EndsWith(Vec<String>),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Number {
    Equals(u64),
    AtLeast(u64),
    AtMost(u64),
}

impl Default for Match {
    fn default() -> Self {
        Self::Any(Vec::new())
    }
}

impl appporter_utils::conv::Conv<Self> for Match {
    fn conv(self) -> Self {
        self
    }
}

impl Text {
    #[must_use]
    pub fn matches(&self, value: &str) -> bool {
        let value = value.to_ascii_lowercase();
        match self {
            Self::Empty => value.is_empty(),
            Self::Equals(candidates) => candidates
                .iter()
                .any(|candidate| candidate.to_ascii_lowercase() == value),
            Self::Contains(candidates) => candidates
                .iter()
                .any(|candidate| value.contains(&candidate.to_ascii_lowercase())),
            Self::StartsWith(candidates) => candidates
                .iter()
                .any(|candidate| value.starts_with(&candidate.to_ascii_lowercase())),
            Self::EndsWith(candidates) => candidates
                .iter()
                .any(|candidate| value.ends_with(&candidate.to_ascii_lowercase())),
        }
    }
}

impl Number {
    #[must_use]
    pub fn matches(&self, value: u64) -> bool {
        match *self {
            Self::Equals(expected) => value == expected,
            Self::AtLeast(expected) => value >= expected,
            Self::AtMost(expected) => value <= expected,
        }
    }
}

impl Match {
    #[must_use]
    pub fn matches(&self, input: &Input) -> bool {
        match self {
            Self::All(rules) => rules.iter().all(|rule| rule.matches(input)),
            Self::Any(rules) => rules.iter().any(|rule| rule.matches(input)),
            Self::Not(rule) => !rule.matches(input),
            Self::Raw(text) => text.matches(&input.raw),
            Self::Normalized(text) => text.matches(&input.normalized),
            Self::HasFs => input.fs.is_some(),
            Self::HasUrl => input.url.is_some(),
            Self::HasName => input.name.is_some(),
            Self::Fs(rule) => input.fs.as_ref().is_some_and(|fs| match rule {
                FsMatch::Path(text) => text.matches(&fs.path.to_string_lossy()),
                FsMatch::FileName(text) => text.matches(&fs.file_name),
                FsMatch::FileStem(text) => text.matches(&fs.file_stem),
                FsMatch::Extension(text) => text.matches(&fs.extension),
                FsMatch::IsDir => fs.is_dir,
                FsMatch::Size(number) => number.matches(fs.size),
                FsMatch::Mime(text) => text.matches(&fs.mime),
                FsMatch::InferredExtension(text) => text.matches(&fs.inferred_extension),
                FsMatch::IsArchive => fs.is_archive,
                FsMatch::IsExecutable => fs.is_executable,
                FsMatch::Entry(text) => fs.entries.iter().any(|entry| text.matches(entry)),
                FsMatch::EntryCount(number) => number.matches(fs.entries.len() as u64),
            }),
            Self::Url(rule) => input.url.as_ref().is_some_and(|url| match rule {
                UrlMatch::Url(text) => text.matches(&url.url),
                UrlMatch::Scheme(text) => text.matches(&url.scheme),
                UrlMatch::Host(text) => text.matches(&url.host),
                UrlMatch::Path(text) => text.matches(&url.path),
                UrlMatch::Segment(text) => url.segments.iter().any(|segment| text.matches(segment)),
                UrlMatch::Query(text) => text.matches(&url.query),
                UrlMatch::Fragment(text) => text.matches(&url.fragment),
                UrlMatch::FileName(text) => text.matches(&url.file_name),
                UrlMatch::Extension(text) => text.matches(&url.extension),
                UrlMatch::StatusCode(number) => number.matches(u64::from(url.status_code)),
                UrlMatch::ContentType(text) => text.matches(&url.content_type),
                UrlMatch::ContentLength(number) => number.matches(url.content_length),
                UrlMatch::AttachmentFileName(text) => text.matches(&url.attachment_file_name),
                UrlMatch::Downloadable => url.downloadable,
            }),
            Self::Name(rule) => input.name.as_ref().is_some_and(|name| match rule {
                NameMatch::Name(text) => text.matches(&name.name),
                NameMatch::Version(text) => text.matches(&name.version),
                NameMatch::Segment(text) => {
                    name.segments.iter().any(|segment| text.matches(segment))
                }
                NameMatch::IsIdentifier => name.is_identifier,
            }),
        }
    }
}
