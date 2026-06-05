use std::fmt;

use appporter_shared::{impl_error_code, impl_error_code_helpers};
use serde::Serialize;

pub(crate) fn next_trace_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};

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
    Unknown,

    Utils(appporter_utils::error::UtilsError),
    Core(appporter_core::error::CoreError),
    App(appporter_app::error::AppError),

    MainWindowNotFound,
}

impl_error_code!(TauriAppError);

impl From<appporter_utils::error::UtilsError> for TauriAppError {
    fn from(error: appporter_utils::error::UtilsError) -> Self {
        Self::Utils(error)
    }
}

impl From<appporter_core::error::CoreError> for TauriAppError {
    fn from(error: appporter_core::error::CoreError) -> Self {
        Self::Core(error)
    }
}

impl From<appporter_app::error::AppError> for TauriAppError {
    fn from(error: appporter_app::error::AppError) -> Self {
        Self::App(error)
    }
}

impl_error_code_helpers!(pub(crate) TauriAppError, MapTauriAppError, OptionTauriAppError);

pub(crate) type CommandResult<T> = Result<T, CommandError>;
pub(crate) type TauriAppResult<T> = Result<T, TauriAppError>;
