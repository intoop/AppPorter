use appporter_utils::{archive, atomic_fs, env_var, folder, icon, path_shim};

use crate::{prelude::*, transaction::registry};

#[derive(Debug, Error)]
pub(crate) enum TransactionError {
    #[error("Failed to clean directory {path}")]
    CleanDir {
        path: PathBuf,
        #[source]
        source: folder::FolderError,
    },
    #[error("Failed to copy directory from {from} to {to}")]
    CopyDir {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: atomic_fs::AtomicFsError,
    },
    #[error("Failed to move directory from {from} to {to}")]
    MoveDir {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: atomic_fs::AtomicFsError,
    },
    #[error("Source path {path} does not exist")]
    SourceNotFound { path: PathBuf },
    #[error("Failed to delete directory {path}")]
    DeleteDir {
        path: PathBuf,
        #[source]
        source: atomic_fs::AtomicFsError,
    },
    #[error("Failed to create shortcut")]
    CreateShortcut(#[source] anyhow::Error),
    #[error("Failed to remove shortcut")]
    DeleteShortcut(#[source] anyhow::Error),
    #[error("Failed to create registry entry")]
    CreateRegistry(#[source] registry::RegistryError),
    #[error("Failed to remove registry entry")]
    RemoveRegistry(#[source] registry::RegistryError),
    #[error("Failed to handle environment variable")]
    EnvVar(#[from] env_var::EnvVarError),
    #[error("Failed to update manifest")]
    UpdateManifest(#[source] anyhow::Error),
    #[error("Failed to create icon")]
    CreateIcon(#[source] icon::IconError),
    #[error("Failed to refresh library app")]
    RefreshLibApp(#[source] anyhow::Error),
    #[error("Failed to extract archive {path}")]
    ExtractArchive {
        path: PathBuf,
        #[source]
        source: archive::ArchiveError,
    },
    #[error("Failed to add to path shim")]
    AddToPathShim(#[source] path_shim::PathShimError),
    #[error("Failed to resolve shortcut path")]
    ResolveShortcutPath,
    #[error("Invalid path")]
    InvalidPath,
    #[error("Failed to set progress sender")]
    SetProgressSender,
    #[error("Failed to get progress sender")]
    GetProgressSender,
}

pub(crate) type TransactionResult<T> = Result<T, TransactionError>;
