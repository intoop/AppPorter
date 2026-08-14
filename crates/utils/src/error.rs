pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;
use std::result;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ArchiveExtractionFailed,
    ArchiveListingFailed,
    ArchiveNotFound,
    ContentLengthUnavailable,
    ExternalCommandFailed,
    ExecutableDirectoryUnavailable,
    FileNotFound,
    FileExtensionUnavailable,
    FileNameUnavailable,
    IconExtractionFailed,
    InvalidArchivePath,
    ParentDirectoryUnavailable,
    PeOptionalHeaderUnavailable,
    ProcessStderrUnavailable,
    ProcessStdoutUnavailable,
    UnsafeArchivePath,
    UnsupportedArchive,
    UnsupportedIconFormat,
    UrlFileNameUnavailable,
    WrongArchivePassword,
}

impl_error_code!(Error);
impl_error_code_helpers!(pub Error);
impl_from_unknown!(
    Error;

    reqwest::Error,
    serde_json::Error,
    std::io::Error,
    std::path::StripPrefixError,
    tokio::task::JoinError,
);
#[cfg(windows)]
impl_from_unknown!(
    Error;

    goblin::error::Error,
);

pub type Result<T> = result::Result<T, Error>;
