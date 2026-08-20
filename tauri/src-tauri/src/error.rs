pub(crate) use appporter_shared::error::MapError;
use appporter_shared::{error::Display, impl_error_code, impl_from_wrapped};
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

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.code)
    }
}

impl std::error::Error for CommandError {}

impl specta::Type for CommandError {
    fn definition(_types: &mut specta::Types) -> specta::datatype::DataType {
        specta::datatype::DataType::Primitive(specta::datatype::Primitive::str)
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

#[derive(Debug, Clone, Copy, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum Error {
    Unknown,

    #[strum(to_string = "{0}")]
    Utils(appporter_utils::error::Error),
    #[strum(to_string = "{0}")]
    Core(appporter_core::error::Error),
    #[strum(to_string = "{0}")]
    App(appporter_app::error::Error),

    MainWindowNotFound,
}

impl_error_code!(Error);
impl_from_wrapped!(
    Error;

    Utils(appporter_utils::error::Error),
    Core(appporter_core::error::Error),
    App(appporter_app::error::Error),
);

pub(crate) type CommandResult<T> = std::result::Result<T, CommandError>;
pub(crate) type Result<T> = std::result::Result<T, Error>;
