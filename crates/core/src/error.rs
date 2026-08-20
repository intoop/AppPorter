pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;
use std::result;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ExecutableDirectoryUnavailable,
    FileNameUnavailable,
    ParentDirectoryUnavailable,
    ProgressStateUnavailable,
    ResourceContentPathUnavailable,
    UnsupportedInputValue,
    FileNotFound,
    IconExtractionFailed,
    FileExtensionUnavailable,
    UnsupportedIconFormat,
}

impl_error_code!(Error);
impl_error_code_helpers!(pub(crate) Error);
impl_from_unknown!(
    Error;

    fs_extra::error::Error,
    serde_json::Error,
    std::io::Error,
    tempfile::PathPersistError,
    tokio::task::JoinError,
    appporter_utils::error::Error
);
#[cfg(windows)]
impl_from_unknown!(
    Error;

    lnks::Error,
    pelite::Error,
);

pub(crate) type Result<T> = result::Result<T, Error>;
