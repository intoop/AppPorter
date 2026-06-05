pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppError {
    Unknown,

    ExecutableDirectoryNotFound,
    InvalidUtf8Path,
    PowerShellCommandFailed,
    TracingAlreadyInitialized,
}

impl_error_code!(AppError);
impl_error_code_helpers!(pub(crate) AppError, MapAppError, OptionAppError);
impl_from_unknown!(
    AppError;

    appporter_utils::error::UtilsError,
    std::io::Error,
    tokio::task::JoinError,
);

pub(crate) type Result<T> = std::result::Result<T, AppError>;
