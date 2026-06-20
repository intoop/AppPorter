use std::result;

pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoreError {
    Unknown,

    ExecutableDirectoryUnavailable,
    InvalidUtf8Path,
    JavaScriptException,
    ProgressStateUnavailable,
    ShortcutPathUnavailable,
    ConfigFnUnavailable,
}

impl_error_code!(CoreError);
impl_error_code_helpers!(pub(crate) CoreError, MapCoreError, OptionCoreError);
impl_from_unknown!(
    CoreError;

    appporter_utils::error::UtilsError,
    rquickjs::Error,
    rquickjs_serde::Error,
    serde_json::Error,
    sqlx::Error,
    std::env::VarError,
    std::io::Error,
    std::num::TryFromIntError,
    std::time::SystemTimeError,
    tokio::task::JoinError,
);

pub(crate) type Result<T> = result::Result<T, CoreError>;
