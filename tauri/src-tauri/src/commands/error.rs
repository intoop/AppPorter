use crate::prelude::*;

#[derive(Debug, Error)]
pub enum CommandError {
    #[error("{0}")]
    Anyhow(#[from] anyhow::Error),
    #[error("{0}")]
    Other(String),
}

pub(crate) type CommandResult<T> = std::result::Result<T, Box<CommandError>>;

pub(crate) trait MapCommandError<T> {
    fn map_cmd_err(self) -> CommandResult<T>;
}

impl<T, E> MapCommandError<T> for std::result::Result<T, E>
where
    CommandError: From<E>,
{
    fn map_cmd_err(self) -> CommandResult<T> {
        self.map_err(|e| Box::new(CommandError::from(e)))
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
        tauri::ipc::InvokeError::from(format!("{err:#?}"))
    }
}

impl From<Box<CommandError>> for tauri::ipc::InvokeError {
    fn from(err: Box<CommandError>) -> Self {
        tauri::ipc::InvokeError::from(format!("{err:#?}"))
    }
}
