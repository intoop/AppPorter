use std::{fmt, sync::OnceLock};

use serde::Serialize;
use tracing_error::ErrorLayer;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt as _, util::SubscriberInitExt as _};

use crate::prelude::*;

#[derive(Debug, Clone)]
pub(crate) struct CommandError {
    code: String,
}

impl CommandError {
    fn from_code(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

macro_rules! impl_from_command_error {
    ($($error:ty),* $(,)?) => {
        $(
            impl From<$error> for CommandError {
                fn from(error: $error) -> Self {
                    Self::from_code(error.to_string())
                }
            }
        )*
    };
}

impl_from_command_error!(
    appporter_app::error::AppError,
    appporter_core::error::CoreError,
    appporter_utils::error::UtilsError,
);

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.code)
    }
}

impl std::error::Error for CommandError {}

pub(crate) type CommandResult<T> = std::result::Result<T, CommandError>;

impl specta::Type for CommandError {
    fn inline(
        _type_map: &mut specta::TypeMap,
        _generics: specta::Generics,
    ) -> specta::datatype::DataType {
        specta::datatype::DataType::Primitive(specta::datatype::PrimitiveType::String)
    }
}

impl From<CommandError> for tauri::ipc::InvokeError {
    fn from(err: CommandError) -> Self {
        tauri::ipc::InvokeError::from(err.to_string())
    }
}

impl From<Box<CommandError>> for tauri::ipc::InvokeError {
    fn from(err: Box<CommandError>) -> Self {
        tauri::ipc::InvokeError::from(err.to_string())
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum TauriAppError {
    ExecutableDirectoryNotFound,
    MainWindowNotFound,
    TracingAlreadyInitialized,
    Unknown,
}

impl TauriAppError {
    pub(crate) fn code(self) -> String {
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

impl fmt::Display for TauriAppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.code())
    }
}

impl std::error::Error for TauriAppError {}

pub(crate) type TauriAppResult<T> = std::result::Result<T, TauriAppError>;

pub(crate) trait MapTauriAppError<T> {
    fn code(self, code: TauriAppError) -> TauriAppResult<T>;
    fn unknown(self) -> TauriAppResult<T>;
}

impl<T, E> MapTauriAppError<T> for std::result::Result<T, E>
where
    E: fmt::Debug,
{
    fn code(self, code: TauriAppError) -> TauriAppResult<T> {
        self.map_err(|error| TauriAppError::from_error(code, error))
    }

    fn unknown(self) -> TauriAppResult<T> {
        self.code(TauriAppError::Unknown)
    }
}

pub(crate) trait OptionTauriAppError<T> {
    fn ok_code(self, code: TauriAppError) -> TauriAppResult<T>;
}

impl<T> OptionTauriAppError<T> for Option<T> {
    fn ok_code(self, code: TauriAppError) -> TauriAppResult<T> {
        self.ok_or(code)
    }
}

pub(crate) fn init_tracing() -> TauriAppResult<()> {
    static LOG_GUARD: OnceLock<tracing_appender::non_blocking::WorkerGuard> = OnceLock::new();

    let log_dir = log_dir()?;
    std::fs::create_dir_all(&log_dir).unknown()?;

    let file_appender = tracing_appender::rolling::daily(&log_dir, "appporter.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);

    if LOG_GUARD.set(guard).is_err() {
        return Err(TauriAppError::TracingAlreadyInitialized);
    }

    let filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::try_new(
            "appporter=debug,appporter_app=debug,appporter_core=debug,appporter_utils=debug,tauri=info",
        )
        .unknown()?,
    };

    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(file_writer)
        .with_ansi(false);

    #[cfg(debug_assertions)]
    tracing_subscriber::registry()
        .with(filter)
        .with(ErrorLayer::default())
        .with(file_layer)
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .try_init()
        .unknown()?;

    #[cfg(not(debug_assertions))]
    tracing_subscriber::registry()
        .with(filter)
        .with(ErrorLayer::default())
        .with(file_layer)
        .try_init()
        .unknown()?;

    Ok(())
}

fn log_dir() -> TauriAppResult<PathBuf> {
    let exe_path = std::env::current_exe().unknown()?;
    let exe_dir = exe_path
        .parent()
        .ok_code(TauriAppError::ExecutableDirectoryNotFound)?;

    Ok(exe_dir.join("logs"))
}
