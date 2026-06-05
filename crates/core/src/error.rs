use std::{fmt, result};

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoreError {
    ExecutableDirectoryUnavailable,
    InvalidUtf8Path,
    JavaScriptException,
    ProgressStateUnavailable,
    ShortcutPathUnavailable,
    Unknown,
}

impl CoreError {
    #[must_use]
    pub fn code(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_else(|| "UNKNOWN".to_owned())
    }

    pub(crate) fn from_error<E>(code: Self, error: E) -> Self
    where
        E: fmt::Debug,
    {
        tracing::error!(code = %code, error = ?error);
        code
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.code())
    }
}

impl std::error::Error for CoreError {}

pub type Result<T> = result::Result<T, CoreError>;

macro_rules! impl_from_unknown {
    ($($error:ty),* $(,)?) => {
        $(
            impl From<$error> for CoreError {
                fn from(error: $error) -> Self {
                    tracing::error!(code = %CoreError::Unknown, error = ?error);
                    CoreError::Unknown
                }
            }
        )*
    };
}

impl_from_unknown!(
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

pub(crate) trait MapCoreError<T> {
    fn code(self, code: CoreError) -> Result<T>;

    fn unknown(self) -> Result<T>
    where
        Self: Sized,
    {
        self.code(CoreError::Unknown)
    }
}

impl<T, E> MapCoreError<T> for result::Result<T, E>
where
    E: fmt::Debug,
{
    fn code(self, code: CoreError) -> Result<T> {
        self.map_err(|error| CoreError::from_error(code, error))
    }
}

pub(crate) trait OptionCoreError<T> {
    fn ok_code(self, code: CoreError) -> Result<T>;
}

impl<T> OptionCoreError<T> for Option<T> {
    fn ok_code(self, code: CoreError) -> Result<T> {
        self.ok_or(code)
    }
}
