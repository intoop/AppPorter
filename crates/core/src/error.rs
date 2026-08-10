pub use appporter_shared::error::ErrorCode;
use appporter_shared::{impl_error_code, impl_error_code_helpers, impl_from_unknown};
use serde::Serialize;
use std::result;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ExecutableDirectoryUnavailable,
    InvalidUtf8Path,
    JavaScriptException,
    ProgressStateUnavailable,
    ShortcutPathUnavailable,
    ConfigFnUnavailable,
    MissingInstanceDefination,
}

impl_error_code!(Error);
impl_error_code_helpers!(pub(crate) Error);
impl_from_unknown!(
    Error;

    appporter_utils::error::Error,
    rquickjs::Error,
    rquickjs_serde::Error,
    serde_json::Error,
    sqlx::Error,
    std::env::VarError,
    std::io::Error,
    std::num::TryFromIntError,
    std::time::SystemTimeError,
    tokio::task::JoinError,
    uuid::Error,
);

pub(crate) type Result<T> = result::Result<T, Error>;
