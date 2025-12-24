use thiserror::Error;

#[derive(Debug, Error)]
pub enum LibraryError {
    #[error("Failed to read directory {path}")]
    ReadDir {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read manifest file {path}")]
    ReadManifest {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to parse manifest JSON")]
    ParseManifest(#[source] serde_json::Error),
    #[error("Failed to remove invalid app directory {path}")]
    RemoveInvalidDir {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to validate library installs")]
    Validation(#[source] std::io::Error),
    #[error("Failed to write manifest file {path}")]
    WriteManifest {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to serialize manifest to JSON")]
    SerializeManifest(#[source] serde_json::Error),
    #[error("App with ID '{id}' not found")]
    AppNotFound { id: String },
    #[error("Failed to get preferences directory")]
    NoPreferencesDir,
    #[error("Failed to initialize library app")]
    InitLibraryApp(#[source] Box<LibraryError>),
    #[error("Failed to get library path")]
    GetLibraryPath(#[source] app_porter_utils::disk::DiskError),
    #[error("Unable to determine full executable path")]
    NoFullExePath,
    #[error("Failed to write manifest atomic")]
    AtomicWrite(#[source] app_porter_utils::atomic_fs::AtomicFsError),
    #[error("Cannot open app: exe_path is not set")]
    NoExePath,
    #[error("Failed to open program")]
    OpenProgram(#[source] app_porter_utils::open::OpenError),
    #[error("Failed to open folder")]
    OpenFolder(#[source] app_porter_utils::open::OpenError),
    #[error("Failed to open registry")]
    OpenRegistry(#[source] app_porter_utils::open::OpenError),
    #[error("Failed to read preferences")]
    ReadPreferences(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to refresh app")]
    Refresh,
    #[error("Failed to send HTTP request")]
    HttpRequest(#[source] reqwest::Error),
    #[error("HTTP error: {status_code}")]
    HttpStatus { status_code: u16 },
    #[error("Failed to get registry key: {message}")]
    RegistryKey { message: String },
    #[error("Failed to recover operation")]
    Recovery(#[source] Box<dyn std::error::Error + Send + Sync>),
}

pub type LibraryResult<T> = Result<T, LibraryError>;
