use crate::prelude::*;

#[derive(Debug, Error)]
pub enum CommandError {
    #[error("Library error: {0}")]
    Library(#[from] app_porter_core::library::LibraryError),
    #[error("Preferences error: {0}")]
    Preferences(#[from] app_porter_core::preferences::PreferencesError),
    #[error("Install error: {0}")]
    Install(#[from] app_porter_core::operations::InstallError),
    #[error("Uninstall error: {0}")]
    Uninstall(#[from] app_porter_core::operations::UninstallError),
    #[error("Reinstall error: {0}")]
    Reinstall(#[from] app_porter_core::operations::ReinstallError),
    #[error("Repair error: {0}")]
    Repair(#[from] app_porter_core::operations::RepairError),
    #[error("Modify error: {0}")]
    Modify(#[from] app_porter_core::operations::ModifyError),
    #[error("Settings error: {0}")]
    Settings(#[from] app_porter_app_services::settings::SettingsError),
    #[error("CLI error: {0}")]
    Cli(#[from] app_porter_app_services::integration::cli::CliError),
    #[error("Context menu error: {0}")]
    ContextMenu(#[from] app_porter_app_services::integration::context_menu::ContextMenuError),
    #[error("Elevate error: {0}")]
    Elevate(#[from] app_porter_app_services::integration::elevate::ElevateError),
    #[error("Exit error: {0}")]
    Exit(#[from] app_porter_app_services::integration::exit::ExitError),
    #[error("Theme error: {0}")]
    Theme(#[from] app_porter_app_services::integration::theme::ThemeError),
    #[error("Archive error: {0}")]
    Archive(#[from] app_porter_utils::archive::ArchiveError),
    #[error("Archive preview error: {0}")]
    ArchivePreview(#[from] app_porter_utils::archive_preview::ArchivePreviewError),
    #[error("Config file error: {0}")]
    ConfigFile(#[from] app_porter_utils::config_file::ConfigFileError),
    #[error("Disk error: {0}")]
    Disk(#[from] app_porter_utils::disk::DiskError),
    #[error("Download error: {0}")]
    Download(#[from] app_porter_utils::download::DownloadError),
    #[error("Environment error: {0}")]
    Env(#[from] app_porter_utils::env::EnvError),
    #[error("Icon error: {0}")]
    Icon(#[from] app_porter_utils::icon::IconError),
    #[error("Metadata error: {0}")]
    Metadata(#[from] app_porter_utils::metadata::MetadataError),
    #[error("Open error: {0}")]
    Open(#[from] app_porter_utils::open::OpenError),
    #[error("Validation error: {0}")]
    Validation(#[from] app_porter_utils::validation::ValidationError),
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
        tauri::ipc::InvokeError::from(err.to_string())
    }
}

impl From<Box<CommandError>> for tauri::ipc::InvokeError {
    fn from(err: Box<CommandError>) -> Self {
        tauri::ipc::InvokeError::from(err.to_string())
    }
}
