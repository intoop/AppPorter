use appporter_shared::{impl_error_code, impl_error_code_helpers};
use serde::Serialize;
use std::{
    fmt,
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) fn next_trace_id() -> u64 {
    static NEXT_TRACE_ID: AtomicU64 = AtomicU64::new(1);
    NEXT_TRACE_ID.fetch_add(1, Ordering::Relaxed)
}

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
    appporter_app::error::Error,
    appporter_core::error::Error,
    appporter_utils::error::Error,
);

#[cfg(windows)]
impl_from_command_error!(appporter_windows_utils::error::Error);

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.code)
    }
}

impl std::error::Error for CommandError {}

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
        Self::from(err.to_string())
    }
}

impl From<Box<CommandError>> for tauri::ipc::InvokeError {
    fn from(err: Box<CommandError>) -> Self {
        Self::from(err.to_string())
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum Error {
    Unknown,

    #[cfg(windows)]
    WindowsUtils(appporter_windows_utils::error::Error),
    Utils(appporter_utils::error::Error),
    Core(appporter_core::error::Error),
    App(appporter_app::error::Error),

    MainWindowNotFound,
}

impl_error_code!(Error);

#[cfg(windows)]
impl From<appporter_windows_utils::error::Error> for Error {
    fn from(error: appporter_windows_utils::error::Error) -> Self {
        Self::WindowsUtils(error)
    }
}

impl From<appporter_utils::error::Error> for Error {
    fn from(error: appporter_utils::error::Error) -> Self {
        Self::Utils(error)
    }
}

impl From<appporter_core::error::Error> for Error {
    fn from(error: appporter_core::error::Error) -> Self {
        Self::Core(error)
    }
}

impl From<appporter_app::error::Error> for Error {
    fn from(error: appporter_app::error::Error) -> Self {
        Self::App(error)
    }
}

impl_error_code_helpers!(pub(crate) Error);

pub(crate) type CommandResult<T> = std::result::Result<T, CommandError>;
pub(crate) type Result<T> = std::result::Result<T, Error>;
