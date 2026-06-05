use std::sync::OnceLock;

use tracing_error::ErrorLayer;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt as _, util::SubscriberInitExt as _};

use crate::prelude::*;

#[derive(Debug, Error)]
pub(crate) enum CommandError {
    #[error("{0}")]
    Anyhow(anyhow::Error),
    #[error("{0}")]
    Error(#[source] Box<dyn std::error::Error + Send + Sync>),
}

pub(crate) type CommandResult<T> = std::result::Result<T, CommandError>;

pub(crate) trait MapCommandError<T> {
    fn e(self) -> CommandResult<T>;
}

impl CommandError {
    pub(crate) fn from_error<E>(error: E) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        Self::Error(Box::new(error))
    }
}

macro_rules! impl_map_command_error {
    ($($error:ty),* $(,)?) => {
        $(
            impl<T> MapCommandError<T> for std::result::Result<T, $error> {
                fn e(self) -> CommandResult<T> {
                    self.map_err(CommandError::from_error)
                }
            }
        )*
    };
}
impl_map_command_error!(
    appporter_app::error::AppError,
    appporter_core::error::CoreError,
    appporter_utils::error::UtilsError,
);

impl<T> MapCommandError<T> for std::result::Result<T, anyhow::Error> {
    fn e(self) -> CommandResult<T> {
        self.map_err(CommandError::Anyhow)
    }
}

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

#[derive(Debug, Error)]
pub(crate) enum TauriAppError {
    #[error("Failed to get executable directory")]
    ExecutableDirectoryNotFound,
    #[error("Failed to get main window")]
    MainWindowNotFound,
    #[error("Tracing has already been initialized")]
    TracingAlreadyInitialized,
}

pub(crate) fn init_tracing() -> anyhow::Result<()> {
    static LOG_GUARD: OnceLock<tracing_appender::non_blocking::WorkerGuard> = OnceLock::new();

    let log_dir = log_dir()?;
    std::fs::create_dir_all(&log_dir)?;

    let file_appender = tracing_appender::rolling::daily(&log_dir, "appporter.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);

    if LOG_GUARD.set(guard).is_err() {
        return Err(TauriAppError::TracingAlreadyInitialized.into());
    }

    let filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::try_new(
            "appporter=debug,appporter_app=debug,appporter_core=debug,appporter_utils=debug,tauri=info",
        )?,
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
        .try_init()?;

    #[cfg(not(debug_assertions))]
    tracing_subscriber::registry()
        .with(filter)
        .with(ErrorLayer::default())
        .with(file_layer)
        .try_init()?;

    Ok(())
}

fn log_dir() -> anyhow::Result<PathBuf> {
    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path
        .parent()
        .ok_or(TauriAppError::ExecutableDirectoryNotFound)?;

    Ok(exe_dir.join("logs"))
}
