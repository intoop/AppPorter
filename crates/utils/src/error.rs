use std::result;

pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UtilsError {
    Unknown,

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
    UnsafeArchivePath,
    UnsupportedArchive,
    UnsupportedIconFormat,
    UrlFileNameUnavailable,
    WrongArchivePassword,
}

impl_error_code!(UtilsError);
impl_error_code_helpers!(pub UtilsError, MapUtilsError, OptionUtilsError);
impl_from_unknown!(
    UtilsError;

    fs_extra::error::Error,
    rand::distr::uniform::Error,
    reqwest::Error,
    serde_json::Error,
    std::env::VarError,
    std::io::Error,
    std::path::StripPrefixError,
    tempfile::PathPersistError,
    tempfile::PersistError,
    tokio::task::JoinError,
    url::ParseError,
);
#[cfg(windows)]
impl_from_unknown!(
    UtilsError;

    base64::DecodeError,
    goblin::error::Error,
    image::ImageError,
    mslnk::MSLinkError,
    systemicons::Error,
);

pub type Result<T> = result::Result<T, UtilsError>;
