pub use appporter_shared::error::{ErrorCode, MapError};
use appporter_shared::{error::Display, impl_error_code, impl_from_unknown};
use std::result;

#[derive(Debug, Clone, Copy, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ExecutableDirectoryUnavailable,
    InvalidConfigValue,
    FileNameUnavailable,
    ParentDirectoryUnavailable,
    ResourceContentPathUnavailable,
    UnsupportedInputValue,
    FileNotFound,
    IconExtractionFailed,
    FileExtensionUnavailable,
    UnsupportedIconFormat,
    GetKnownFolderPathFailed,
    InvalidExeSubsystem,
    PorterNotFound,
    ConfigHandlerUnavailable,
    ConfigCancelled,
}

impl_error_code!(Error);
impl_from_unknown!(
    Error;

    fs_extra::error::Error,
    serde_json::Error,
    std::io::Error,
    tempfile::PathPersistError,
);
#[cfg(windows)]
impl_from_unknown!(
    Error;

    lnks::Error,
    pelite::Error,
);

pub(crate) type Result<T> = result::Result<T, Error>;
