use std::fmt;

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppError {
    InvalidUtf8Path,
    PowerShellCommandFailed,
    Unknown,
}

impl AppError {
    #[must_use]
    pub fn code(self) -> String {
        match serde_json::to_value(self) {
            Ok(serde_json::Value::String(code)) => code,
            _ => "UNKNOWN".to_owned(),
        }
    }

    pub(crate) fn from_error<E: fmt::Debug>(code: Self, error: E) -> Self {
        tracing::error!(code = %code, error = ?error);
        code
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.code())
    }
}

impl std::error::Error for AppError {}

pub type Result<T> = std::result::Result<T, AppError>;

macro_rules! impl_from_unknown {
    ($($error:ty),* $(,)?) => {
        $(
            impl From<$error> for AppError {
                fn from(error: $error) -> Self {
                    Self::from_error(Self::Unknown, error)
                }
            }
        )*
    };
}

impl_from_unknown!(
    appporter_utils::error::UtilsError,
    std::io::Error,
    tokio::task::JoinError,
);

pub(crate) trait MapAppError<T> {
    fn code(self, code: AppError) -> Result<T>;
    fn unknown(self) -> Result<T>;
}

impl<T, E> MapAppError<T> for std::result::Result<T, E>
where
    E: fmt::Debug,
{
    fn code(self, code: AppError) -> Result<T> {
        self.map_err(|error| AppError::from_error(code, error))
    }

    fn unknown(self) -> Result<T> {
        self.code(AppError::Unknown)
    }
}

pub(crate) trait OptionAppError<T> {
    fn ok_code(self, code: AppError) -> Result<T>;
}

impl<T> OptionAppError<T> for Option<T> {
    fn ok_code(self, code: AppError) -> Result<T> {
        self.ok_or(code)
    }
}
