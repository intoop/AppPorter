use app_porter_utils::{
    archive, archive::ArchiveError, atomic_fs, atomic_fs::AtomicFsError, folder,
    folder::FolderError, icon, icon::IconError, validation::InstallSource,
};

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("Failed to initialize library app")]
    InitLibraryApp(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to start install transaction")]
    StartTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to prepare install steps")]
    PrepareInstall(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to execute install transaction")]
    ExecuteTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to send progress update")]
    SendProgress(#[source] tokio::sync::mpsc::error::SendError<u32>),
    #[error("Failed to prepare temp directory at {path}")]
    PrepareTemp {
        path: PathBuf,
        #[source]
        source: FolderError,
    },
    #[error("Invalid executable path")]
    InvalidExePath,
    #[error("Failed to copy executable {from} to {to}")]
    CopyExecutable {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to extract archive {path}")]
    ExtractArchive {
        path: PathBuf,
        #[source]
        source: ArchiveError,
    },
    #[error("Failed to read folder source {path}")]
    ReadFolderSource {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read entry in folder {path}")]
    ReadEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to copy directory {from} to {to}")]
    CopyDirectory {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: AtomicFsError,
    },
    #[error("Failed to copy file {from} to {to}")]
    CopyFile {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to flatten folders with entry {entry} under {path}")]
    FlattenWithEntry {
        entry: PathBuf,
        path: PathBuf,
        #[source]
        source: FolderError,
    },
    #[error("Failed to flatten folders under {path}")]
    Flatten {
        path: PathBuf,
        #[source]
        source: FolderError,
    },
    #[error("Failed to write custom icon into {path}")]
    WriteIcon {
        path: PathBuf,
        #[source]
        source: IconError,
    },
}

pub type InstallResult<T> = Result<T, InstallError>;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
pub struct InstallConfig {
    #[serde(flatten)]
    pub lib_app: LibraryApp,
    pub source: InstallSource,
}

impl InstallConfig {
    pub async fn new() -> InstallResult<InstallConfig> {
        Ok(InstallConfig {
            lib_app: LibraryApp::new()
                .await
                .map_err(|e| InstallError::InitLibraryApp(Box::new(e)))?,
            ..Default::default()
        })
    }
}

pub async fn install(config: InstallConfig, tx: &OptionalSender<u32>) -> InstallResult<LibraryApp> {
    let mut transaction = Transaction::new(config.lib_app.clone())
        .await
        .map_err(|e| InstallError::StartTransaction(Box::new(e)))?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Installing,
    )));

    match install_setup(&mut transaction, &config.source, tx)
        .await
        .map_err(|e| InstallError::PrepareInstall(Box::new(e)))
    {
        Ok(()) => {
            transaction.add_task(Task::UpdateOperationStatus(None));
            transaction.add_task(Task::UpdateManifest);
            transaction.add_task(Task::CleanupTemp);
            transaction.add_task(Task::CleanupBackup);

            match transaction
                .execute()
                .await
                .map_err(|e| InstallError::ExecuteTransaction(Box::new(e)))
            {
                Ok(()) => {
                    let result = transaction.lib_app().clone();
                    transaction.commit();
                    Ok(result)
                }
                Err(err) => {
                    transaction.abort().await;
                    Err(err)
                }
            }
        }
        Err(err) => {
            transaction.abort().await;
            Err(err)
        }
    }
}

async fn install_setup(
    transaction: &mut Transaction,
    source: &InstallSource,
    tx: &OptionalSender<u32>,
) -> InstallResult<()> {
    tx.send(1).await.map_err(InstallError::SendProgress)?;

    let lib_app = transaction.lib_app_mut();

    folder::clean(&lib_app.temp_path)
        .await
        .map_err(|source| InstallError::PrepareTemp {
            path: lib_app.temp_path.clone(),
            source,
        })?;

    match source {
        InstallSource::Executable(path) => {
            let file_name = path.file_name().ok_or(InstallError::InvalidExePath)?;
            let target_path = lib_app.temp_path.join(file_name);
            tokio::fs::copy(path, &target_path)
                .await
                .map_err(|source| InstallError::CopyExecutable {
                    from: path.clone(),
                    to: target_path.clone(),
                    source,
                })?;
        }
        InstallSource::Archive(source_config) => {
            archive::extract(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                tx,
                lib_app.app.archive_password.as_deref(),
            )
            .await
            .map_err(|source| InstallError::ExtractArchive {
                path: source_config.path.clone(),
                source,
            })?;
        }
        InstallSource::Folder(source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = tokio::fs::read_dir(&source_path).await.map_err(|source| {
                InstallError::ReadFolderSource {
                    path: source_path.clone(),
                    source,
                }
            })?;

            while let Some(entry) =
                entries
                    .next_entry()
                    .await
                    .map_err(|source| InstallError::ReadEntry {
                        path: source_path.clone(),
                        source,
                    })?
            {
                let source_entry = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source_entry.is_dir() {
                    atomic_fs::async_copy_dir(&source_entry, &target)
                        .await
                        .map_err(|source| InstallError::CopyDirectory {
                            from: source_entry.clone(),
                            to: target.clone(),
                            source,
                        })?;
                } else {
                    tokio::fs::copy(&source_entry, &target)
                        .await
                        .map_err(|source| InstallError::CopyFile {
                            from: source_entry.clone(),
                            to: target.clone(),
                            source,
                        })?;
                }
            }
        }
    }

    tx.send(99).await.map_err(InstallError::SendProgress)?;

    {
        let lib_app = transaction.lib_app_mut();

        match source {
            InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
                if let Some(exe_path) = &source_config.exe_path {
                    lib_app.app.exe_path =
                        folder::flatten(&lib_app.temp_path, Some(exe_path.clone()))
                            .await
                            .map_err(|source| InstallError::FlattenWithEntry {
                                entry: exe_path.clone(),
                                path: lib_app.temp_path.clone(),
                                source,
                            })?;
                } else {
                    folder::flatten(&lib_app.temp_path, None)
                        .await
                        .map_err(|source| InstallError::Flatten {
                            path: lib_app.temp_path.clone(),
                            source,
                        })?;
                }
            }
            InstallSource::Executable(path) => {
                if let Some(file_name) = path.file_name() {
                    lib_app.app.exe_path = Some(PathBuf::from(file_name));
                }
            }
        }
    }

    let temp_path = transaction.lib_app().temp_path.clone();
    transaction.add_task(Task::MoveToContents { from: temp_path });
    transaction.add_task(Task::BackupContents);

    tx.send(100).await.map_err(InstallError::SendProgress)?;

    let (
        has_exe,
        needs_icon,
        desktop_shortcut,
        start_menu_shortcut,
        registry_key,
        icon_data,
        install_path_clone,
    ) = {
        let lib_app = transaction.lib_app();
        (
            lib_app.app.exe_path.is_some(),
            lib_app.app.config.custom_icon && lib_app.app.info.icon.is_some(),
            lib_app.app.config.desktop_shortcut,
            lib_app.app.config.start_menu_shortcut,
            lib_app.app.config.registry_key,
            lib_app.app.info.icon.clone(),
            lib_app.install_path.clone(),
        )
    };

    if has_exe {
        if needs_icon && let Some(icon) = &icon_data {
            let _icon_path =
                icon::from_base64(icon, &install_path_clone)
                    .await
                    .map_err(|source| InstallError::WriteIcon {
                        path: install_path_clone.clone(),
                        source,
                    })?;
        }

        if desktop_shortcut {
            transaction.add_task(Task::CreateDesktopShortcut);
        }

        if start_menu_shortcut {
            transaction.add_task(Task::CreateStartMenuShortcut);
        }

        if registry_key {
            transaction.add_task(Task::CreateRegistry);
        }
    }

    {
        let lib_app = transaction.lib_app_mut();
        match source {
            InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
                if let Some(entries) = &lib_app.app.config.path_entries {
                    let new_entries = if !source_config.path_entries.is_empty() {
                        source_config
                            .path_entries
                            .iter()
                            .map(|p| lib_app.contents_path.join(p))
                            .collect()
                    } else if entries.is_empty() {
                        vec![lib_app.contents_path.clone()]
                    } else {
                        entries.clone()
                    };

                    lib_app.app.config.path_entries = Some(new_entries.clone());
                    transaction.add_task(Task::AddToPath { paths: new_entries });
                }
            }
            InstallSource::Executable(_) => {
                if let Some(entries) = &lib_app.app.config.path_entries
                    && !entries.is_empty()
                {
                    let new_entries = vec![lib_app.contents_path.clone()];
                    lib_app.app.config.path_entries = Some(new_entries.clone());
                    transaction.add_task(Task::AddToPath { paths: new_entries });
                }
            }
        }
    }

    tx.send(101).await.map_err(InstallError::SendProgress)?;

    Ok(())
}
