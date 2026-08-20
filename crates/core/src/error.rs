pub use appporter_shared::error::{ErrorCode, MapError};
use appporter_shared::{error::Display, impl_error_code, impl_from_unknown, impl_from_wrapped};
use std::result;

#[derive(Debug, Clone, Copy, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    #[strum(to_string = "{0}")]
    Utils(appporter_utils::error::Error),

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
impl_from_wrapped!(
    Error;

    Utils(appporter_utils::error::Error),
);
impl_from_unknown!(
    Error;

    fs_extra::error::Error,
    serde_json::Error,
    std::io::Error,
    tempfile::PathPersistError,
    tokio::task::JoinError,
);
#[cfg(windows)]
impl_from_unknown!(
    Error;

    lnks::Error,
    pelite::Error,
);

pub(crate) type Result<T> = result::Result<T, Error>;
