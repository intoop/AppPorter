use app_porter_utils::{
    archive, archive::ArchiveError, atomic_fs, atomic_fs::AtomicFsError, folder,
    folder::FolderError, validation::InstallSource,
};
use thiserror::Error;

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

#[derive(Debug, Error)]
pub enum ReinstallError {
    #[error("Failed to start reinstall transaction")]
    StartTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to setup reinstall")]
    Setup(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to execute reinstall transaction")]
    ExecuteTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to send progress update")]
    SendProgress(#[source] tokio::sync::mpsc::error::SendError<u32>),
    #[error("Failed to move directory")]
    MoveDir(#[source] AtomicFsError),
    #[error("Failed to clean temp path")]
    CleanTemp(#[source] FolderError),
    #[error("Invalid executable path")]
    InvalidExePath,
    #[error("Failed to copy file")]
    Copy(#[source] AtomicFsError),
    #[error("Failed to extract archive")]
    ExtractArchive(#[source] ArchiveError),
    #[error("Failed to read directory")]
    ReadDir(#[source] std::io::Error),
    #[error("Failed to read entry")]
    ReadEntry(#[source] std::io::Error),
    #[error("Failed to copy directory")]
    CopyDir(#[source] AtomicFsError),
    #[error("Failed to repair")]
    Repair(#[source] super::repair::RepairError),
}

pub type ReinstallResult<T> = Result<T, ReinstallError>;

pub async fn reinstall(
    lib_app: LibraryApp,
    source: InstallSource,
    tx: &OptionalSender<u32>,
) -> ReinstallResult<()> {
    let mut transaction = Transaction::new(lib_app.clone())
        .await
        .map_err(|e| ReinstallError::StartTransaction(Box::new(e)))?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Reinstalling,
    )));

    match reinstall_setup(&mut transaction, source, tx)
        .await
        .map_err(|e| ReinstallError::Setup(Box::new(e)))
    {
        Ok(()) => {
            transaction
                .execute()
                .await
                .map_err(|e| ReinstallError::ExecuteTransaction(Box::new(e)))?;
            transaction.commit();
            Ok(())
        }
        Err(err) => {
            transaction.abort().await;
            Err(err)
        }
    }
}

async fn reinstall_setup(
    transaction: &mut Transaction,
    source: InstallSource,
    tx: &OptionalSender<u32>,
) -> ReinstallResult<()> {
    tx.send(1).await.map_err(ReinstallError::SendProgress)?;

    let lib_app = transaction.lib_app().clone();

    if lib_app.contents_path.exists() {
        let temp_old_path = lib_app
            .backup_path
            .join(format!("contents_old_{}", uuid::Uuid::new_v4()));
        atomic_fs::async_move_dir(&lib_app.contents_path, &temp_old_path)
            .await
            .map_err(ReinstallError::MoveDir)?;
    }

    folder::clean(&lib_app.temp_path)
        .await
        .map_err(ReinstallError::CleanTemp)?;

    match source {
        InstallSource::Executable(ref path) => {
            let file_name = path.file_name().ok_or(ReinstallError::InvalidExePath)?;
            let target_path = lib_app.temp_path.join(file_name);
            atomic_fs::async_copy(path, &target_path)
                .await
                .map_err(ReinstallError::Copy)?;
        }
        InstallSource::Archive(ref source_config) => {
            archive::extract(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                tx,
                lib_app.app.archive_password.as_deref(),
            )
            .await
            .map_err(ReinstallError::ExtractArchive)?;
        }
        InstallSource::Folder(ref source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = tokio::fs::read_dir(&source_path)
                .await
                .map_err(ReinstallError::ReadDir)?;

            while let Some(entry) = entries
                .next_entry()
                .await
                .map_err(ReinstallError::ReadEntry)?
            {
                let source = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source.is_dir() {
                    atomic_fs::async_copy_dir(&source, &target)
                        .await
                        .map_err(ReinstallError::CopyDir)?;
                } else {
                    atomic_fs::async_copy(&source, &target)
                        .await
                        .map_err(ReinstallError::Copy)?;
                }
            }
        }
    }

    tx.send(99).await.map_err(ReinstallError::SendProgress)?;

    transaction.add_task(Task::MoveToContents {
        from: lib_app.temp_path.clone(),
    });

    tx.send(100).await.map_err(ReinstallError::SendProgress)?;

    let lib_app_clone = transaction.lib_app().clone();
    super::repair(lib_app_clone.clone())
        .await
        .map_err(ReinstallError::Repair)?;

    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);
    transaction.add_task(Task::CleanupBackup);

    tx.send(101).await.map_err(ReinstallError::SendProgress)?;

    Ok(())
}
