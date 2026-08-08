pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ExecutableDirectoryNotFound,
    InvalidUtf8Path,
    PowerShellCommandFailed,
    TracingAlreadyInitialized,
}

impl_error_code!(Error);
impl_error_code_helpers!(pub(crate) Error);
impl_from_unknown!(
    Error;

    appporter_utils::error::Error,
    appporter_windows_utils::error::Error,
    std::io::Error,
    tokio::task::JoinError,
);

pub(crate) type Result<T> = std::result::Result<T, Error>;
