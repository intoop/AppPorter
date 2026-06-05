use std::{fmt, result};

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UtilsError {
    ArchiveExtractionFailed,
    ArchiveListingFailed,
    ArchiveNotFound,
    CompilationFailed,
    ContentLengthUnavailable,
    ExternalCommandFailed,
    ExecutableDirectoryUnavailable,
    ExecutableNotFound,
    FileNotFound,
    FileExtensionUnavailable,
    FileNameUnavailable,
    IconExtractionFailed,
    InvalidArchivePath,
    InvalidBase64DataUrl,
    InvalidUtf8,
    NoDisksDetected,
    ParentDirectoryUnavailable,
    PeOptionalHeaderUnavailable,
    ProcessStderrUnavailable,
    ProcessStdoutUnavailable,
    RenameFailed,
    SidOutputInvalid,
    Unknown,
    UnsafeArchivePath,
    UnsupportedArchive,
    UnsupportedIconFormat,
    UrlFileNameUnavailable,
    WrongArchivePassword,
}

impl UtilsError {
    #[must_use]
    pub fn code(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_else(|| "UNKNOWN".to_owned())
    }

    pub fn from_error<E>(code: Self, error: E) -> Self
    where
        E: fmt::Debug,
    {
        tracing::error!(code = %code, error = ?error);
        code
    }

    pub fn log<T>(self) -> Result<T> {
        tracing::error!(code = %self);
        Err(self)
    }

    pub fn fail_with<T, E>(code: Self, error: E) -> Result<T>
    where
        E: fmt::Debug,
    {
        Err(Self::from_error(code, error))
    }
}

impl fmt::Display for UtilsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.code())
    }
}

impl std::error::Error for UtilsError {}

pub type Result<T> = result::Result<T, UtilsError>;

macro_rules! impl_from_unknown {
    ($($error:ty),* $(,)?) => {
        $(
            impl From<$error> for UtilsError {
                fn from(error: $error) -> Self {
                    tracing::error!(code = %UtilsError::Unknown, error = ?error);
                    UtilsError::Unknown
                }
            }
        )*
    };
}

impl_from_unknown!(
    base64::DecodeError,
    fs_extra::error::Error,
    goblin::error::Error,
    image::ImageError,
    mslnk::MSLinkError,
    rand::distr::uniform::Error,
    reqwest::Error,
    serde_json::Error,
    std::env::VarError,
    std::io::Error,
    std::path::StripPrefixError,
    systemicons::Error,
    tempfile::PathPersistError,
    tempfile::PersistError,
    tokio::task::JoinError,
    url::ParseError,
);

pub trait MapUtilsError<T> {
    fn code(self, code: UtilsError) -> Result<T>;

    fn unknown(self) -> Result<T>
    where
        Self: Sized,
    {
        self.code(UtilsError::Unknown)
    }
}

impl<T, E> MapUtilsError<T> for result::Result<T, E>
where
    E: fmt::Debug,
{
    fn code(self, code: UtilsError) -> Result<T> {
        self.map_err(|error| UtilsError::from_error(code, error))
    }
}

pub trait OptionUtilsError<T> {
    fn ok_code(self, code: UtilsError) -> Result<T>;
}

impl<T> OptionUtilsError<T> for Option<T> {
    fn ok_code(self, code: UtilsError) -> Result<T> {
        self.ok_or(code)
    }
}
