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
    InvalidUtf8Path,
    ParentDirectoryUnavailable,
    ProgressStateUnavailable,
    ShortcutPathUnavailable,
    ConfigFnUnavailable,
    MissingInstanceDefination,
    ResourceContentPathUnavailable,
}

impl_error_code!(Error);
impl_error_code_helpers!(pub(crate) Error);
impl_from_unknown!(
    Error;

    appporter_utils::error::Error,
    fs_extra::error::Error,
    serde_json::Error,
    sqlx::Error,
    std::io::Error,
    tempfile::PathPersistError,
    tokio::task::JoinError,
);
#[cfg(windows)]
impl_from_unknown!(
    Error;

    mslnk::MSLinkError,
);

pub(crate) type Result<T> = result::Result<T, Error>;
