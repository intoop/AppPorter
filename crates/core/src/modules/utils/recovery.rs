use app_porter_utils::{atomic_fs, folder, path, shortcuts};
use mslnk::ShellLink;

use super::{
    integrity::BackupManifest,
    transaction::{Task, Transaction},
    wal::{WalAction, WalEntry, WalLog, WalManager, WalStatus},
};
use crate::{
    library::{App, OperationStatus},
    prelude::*,
    utils::registry,
};

#[derive(Debug, Error)]
pub(crate) enum RecoveryError {
    #[error("Failed to save WAL log")]
    SaveWal(#[source] super::wal::WalError),
    #[error("No backup manifest found")]
    NoBackupManifest,
    #[error("Failed to read backup manifest")]
    ReadManifest(#[source] std::io::Error),
    #[error("Failed to parse backup manifest")]
    ParseManifest(#[source] serde_json::Error),
    #[error("Failed to load backup manifest")]
    LoadManifest(#[source] super::integrity::IntegrityError),
    #[error("Failed to verify backup")]
    VerifyBackup(#[source] super::integrity::IntegrityError),
    #[error("Failed to create shortcut")]
    CreateShortcut(#[source] anyhow::Error),
    #[error("Failed to create registry entry")]
    CreateRegistry(#[source] registry::RegistryError),
    #[error("Failed to copy directory")]
    CopyDir(#[source] atomic_fs::AtomicFsError),
    #[error("Failed to move directory")]
    MoveDir(#[source] atomic_fs::AtomicFsError),
    #[error("Failed to update manifest")]
    UpdateManifest(#[source] anyhow::Error),
    #[error("Unknown operation status: {status}")]
    UnknownStatus { status: String },
    #[error("Rollback failed: {message}")]
    RollbackFailed { message: String },
    #[error("Failed to create library app")]
    CreateLibraryApp(#[source] anyhow::Error),
    #[error("Failed to create transaction")]
    CreateTransaction(#[source] super::transaction::TransactionError),
}

pub(crate) type RecoveryResult<T> = Result<T, RecoveryError>;

#[derive(Debug, Clone)]
pub(crate) struct RecoveryManager {
    lib_app: LibraryApp,
}

impl RecoveryManager {
    #[must_use]
    pub(crate) fn new(lib_app: LibraryApp) -> Self {
        Self { lib_app }
    }

    pub(crate) async fn recover(&self) -> RecoveryResult<RecoveryAction> {
        eprintln!("Starting recovery for app: {}", self.lib_app.app.info.name);

        let wal_manager = WalManager::new(self.lib_app.backup_path.clone());

        if wal_manager.has_pending_operation().await {
            eprintln!("Found pending WAL operation, attempting recovery");
            return self.recover_from_wal(&wal_manager).await;
        }

        if let Some(operation_status) = &self.lib_app.app.operation_status {
            eprintln!("Found operation status: {operation_status:?}, attempting recovery");
            return Self::recover_from_operation_status(&self.lib_app, operation_status).await;
        }

        eprintln!("No recovery needed for app: {}", self.lib_app.app.info.name);
        Ok(RecoveryAction::None)
    }

    async fn recover_from_wal(&self, wal_manager: &WalManager) -> RecoveryResult<RecoveryAction> {
        let mut wal_log = match wal_manager.load_log().await {
            Ok(log) => log,
            Err(e) => {
                eprintln!("Failed to load WAL log: {e:?}, attempting full restore");
                self.restore_from_backup().await?;
                return Ok(RecoveryAction::Restored);
            }
        };

        if !wal_log.verify_checksum() {
            eprintln!("WAL checksum verification failed, WAL may be corrupted");
            eprintln!("Executing rollback and restore from backup");

            let rollback_result = self
                .execute_rollback_from_wal(&mut wal_log, wal_manager)
                .await;

            match rollback_result {
                Ok(()) => {
                    eprintln!("Rollback completed successfully");
                    return Ok(RecoveryAction::RolledBack);
                }
                Err(e) => {
                    eprintln!("Rollback failed: {e:?}, attempting full restore");
                    self.restore_from_backup().await?;
                    return Ok(RecoveryAction::Restored);
                }
            }
        }

        if wal_log.is_completed() {
            eprintln!("WAL operation completed, cleaning up");
            let _ = wal_manager.cleanup().await;
            return Ok(RecoveryAction::CleanupOnly);
        }

        if wal_log.needs_rollback() {
            eprintln!("WAL indicates operation failure (has failed entries)");
            eprintln!("Executing rollback");

            match self
                .execute_rollback_from_wal(&mut wal_log, wal_manager)
                .await
            {
                Ok(()) => {
                    eprintln!("Rollback completed successfully");
                    return Ok(RecoveryAction::RolledBack);
                }
                Err(e) => {
                    eprintln!("Rollback failed: {e:?}, attempting full restore");
                    self.restore_from_backup().await?;
                    return Ok(RecoveryAction::Restored);
                }
            }
        }

        let incomplete = wal_log.get_incomplete_entries();
        if !incomplete.is_empty() {
            eprintln!(
                "Found {} incomplete WAL entries, attempting replay",
                incomplete.len()
            );

            match self.replay_wal_operations(&mut wal_log, wal_manager).await {
                Ok(()) => {
                    eprintln!("WAL replay completed successfully");
                    return Ok(RecoveryAction::Replayed);
                }
                Err(e) => {
                    eprintln!("WAL replay failed: {e:?}");
                    eprintln!("Attempting rollback");

                    match self
                        .execute_rollback_from_wal(&mut wal_log, wal_manager)
                        .await
                    {
                        Ok(()) => {
                            eprintln!("Rollback completed successfully");
                            return Ok(RecoveryAction::RolledBack);
                        }
                        Err(rollback_err) => {
                            eprintln!("Rollback also failed: {rollback_err:?}");
                            eprintln!("Attempting full restore from backup");
                            self.restore_from_backup().await?;
                            return Ok(RecoveryAction::Restored);
                        }
                    }
                }
            }
        }

        Ok(RecoveryAction::None)
    }

    async fn replay_wal_operations(
        &self,
        wal_log: &mut WalLog,
        wal_manager: &WalManager,
    ) -> RecoveryResult<()> {
        let incomplete_entries: Vec<WalEntry> = wal_log
            .get_incomplete_entries()
            .iter()
            .map(|e| (*e).clone())
            .collect();

        for (idx, entry) in incomplete_entries.iter().enumerate() {
            eprintln!(
                "Replaying entry {}/{}: {:?}",
                idx + 1,
                incomplete_entries.len(),
                entry.action
            );

            wal_log.update_entry_status(entry.sequence, WalStatus::InProgress);
            wal_manager
                .save_log(wal_log)
                .await
                .map_err(RecoveryError::SaveWal)?;

            match self.replay_wal_entry(entry).await {
                Ok(()) => {
                    eprintln!("Successfully replayed entry {}", entry.sequence);
                    wal_log.update_entry_status(entry.sequence, WalStatus::Completed);
                    wal_manager
                        .save_log(wal_log)
                        .await
                        .map_err(RecoveryError::SaveWal)?;
                }
                Err(e) => {
                    eprintln!("Failed to replay WAL entry {}: {:?}", entry.sequence, e);
                    wal_log.update_entry_status(entry.sequence, WalStatus::Failed);
                    wal_manager
                        .save_log(wal_log)
                        .await
                        .map_err(RecoveryError::SaveWal)?;
                    return Err(e);
                }
            }
        }

        eprintln!("All WAL entries replayed successfully");
        let _ = wal_manager.cleanup().await;
        Ok(())
    }

    async fn replay_wal_entry(&self, entry: &WalEntry) -> RecoveryResult<()> {
        match &entry.action {
            WalAction::BackupManifest { path } => {
                if !path.exists() {
                    let manifest_path = self.lib_app.install_path.join("manifest.json");
                    if manifest_path.exists() {
                        atomic_fs::async_copy(&manifest_path, path)
                            .await
                            .map_err(RecoveryError::CopyDir)?;
                    }
                }
            }
            WalAction::BackupContents { from, to } => {
                if !to.exists() && from.exists() {
                    atomic_fs::async_copy_dir(from, to)
                        .await
                        .map_err(RecoveryError::CopyDir)?;
                }
            }
            WalAction::MoveDirectory { from, to } => {
                if !to.exists() && from.exists() {
                    atomic_fs::async_move_dir(from, to)
                        .await
                        .map_err(RecoveryError::MoveDir)?;
                } else if to.exists() && !from.exists() {
                }
            }
            WalAction::CopyDirectory { from, to } => {
                if from.exists() && !to.exists() {
                    atomic_fs::async_copy_dir(from, to)
                        .await
                        .map_err(RecoveryError::CopyDir)?;
                }
            }
            WalAction::RemoveDirectory { path } => {
                if path.exists() {
                    atomic_fs::async_delete_dir(path)
                        .await
                        .map_err(RecoveryError::MoveDir)?;
                }
            }
            WalAction::CreateShortcut {
                shortcut_type,
                path: _,
            } => {
                if let Some(exe_path) = &self.lib_app.full_exe_path {
                    let shell_link = ShellLink::new(exe_path)
                        .map_err(|e| RecoveryError::CreateShortcut(e.into()))?;

                    if shortcut_type == "desktop" {
                        let _ = shortcuts::desktop::remove(&self.lib_app.app.info.name).await;
                        shortcuts::desktop::create(&shell_link, &self.lib_app.app.info.name)
                            .map_err(|e| RecoveryError::CreateShortcut(e.into()))?;
                    } else if shortcut_type == "start_menu" {
                        let _ = shortcuts::start_menu::remove(
                            &self.lib_app.app.install_scope,
                            &self.lib_app.app.id,
                        )
                        .await;
                        shortcuts::start_menu::create(
                            &shell_link,
                            &self.lib_app.app.install_scope,
                            &self.lib_app.app.id,
                            &self.lib_app.app.info.name,
                        )
                        .await
                        .map_err(|e| RecoveryError::CreateShortcut(e.into()))?;
                    }
                }
            }
            WalAction::RemoveShortcut {
                shortcut_type,
                path: _,
            } => {
                if shortcut_type == "desktop" {
                    let _ = shortcuts::desktop::remove(&self.lib_app.app.info.name).await;
                } else if shortcut_type == "start_menu" {
                    let _ = shortcuts::start_menu::remove(
                        &self.lib_app.app.install_scope,
                        &self.lib_app.app.id,
                    )
                    .await;
                }
            }
            WalAction::CreateRegistry { .. } => {
                let _ = registry::remove(&self.lib_app.app.id, self.lib_app.app.install_scope);
                registry::create(&self.lib_app.app, &self.lib_app.contents_path)
                    .map_err(RecoveryError::CreateRegistry)?;
            }
            WalAction::RemoveRegistry { .. } => {
                let _ = registry::remove(&self.lib_app.app.id, self.lib_app.app.install_scope);
            }
            WalAction::AddToPath { paths } => {
                if let Err(e) = path::add(paths, &self.lib_app.app.install_scope) {
                    eprintln!("Warning: Failed to add to PATH during WAL replay: {e:?}");
                }
            }
            WalAction::RemoveFromPath { paths } => {
                if let Err(e) = path::remove(paths, &self.lib_app.app.install_scope) {
                    eprintln!("Warning: Failed to remove from PATH during WAL replay: {e:?}");
                }
            }
            WalAction::UpdateManifest { .. } => {
                let mut lib_app_clone = self.lib_app.clone();
                lib_app_clone
                    .update_manifest()
                    .await
                    .map_err(|e| RecoveryError::UpdateManifest(e.into()))?;
            }
            WalAction::UpdateOperationStatus { status } => {
                let mut lib_app_clone = self.lib_app.clone();
                if status == "none" {
                    lib_app_clone.app.operation_status = None;
                } else {
                    lib_app_clone.app.operation_status = Some(match status.as_str() {
                        "installing" => OperationStatus::Installing,
                        "uninstalling" => OperationStatus::Uninstalling,
                        "updating" => OperationStatus::Updating,
                        "repairing" => OperationStatus::Repairing,
                        "modifying" => OperationStatus::Modifying,
                        "reinstalling" => OperationStatus::Reinstalling,
                        _ => {
                            return Err(RecoveryError::UnknownStatus {
                                status: status.clone(),
                            })
                        }
                    });
                }
                lib_app_clone
                    .update_manifest()
                    .await
                    .map_err(|e| RecoveryError::UpdateManifest(e.into()))?;
            }
        }
        Ok(())
    }

    async fn execute_rollback_from_wal(
        &self,
        wal_log: &mut WalLog,
        wal_manager: &WalManager,
    ) -> RecoveryResult<()> {
        let completed_entries: Vec<WalEntry> = wal_log
            .get_completed_entries()
            .iter()
            .map(|e| (*e).clone())
            .collect();
        let mut rollback_errors = Vec::new();

        for entry in completed_entries.iter().rev() {
            match self.rollback_wal_entry(entry).await {
                Ok(()) => {
                    wal_log.update_entry_status(entry.sequence, WalStatus::RolledBack);
                    if let Err(e) = wal_manager.save_log(wal_log).await {
                        eprintln!(
                            "Warning: Failed to save WAL after rollback entry {}: {:?}",
                            entry.sequence, e
                        );
                    }
                }
                Err(e) => {
                    let error_msg =
                        format!("Failed to rollback WAL entry {}: {:?}", entry.sequence, e);
                    eprintln!("Error: {error_msg}");
                    rollback_errors.push(error_msg);
                }
            }
        }

        match self.restore_from_backup().await {
            Ok(()) => {
                if !rollback_errors.is_empty() {
                    eprintln!(
                        "Backup restored, but {} rollback operations failed",
                        rollback_errors.len()
                    );
                    for error in &rollback_errors {
                        eprintln!("  - {error}");
                    }
                }
            }
            Err(e) => {
                eprintln!("Critical: Backup restoration failed: {e:?}");
                if !rollback_errors.is_empty() {
                    eprintln!("Additional rollback errors:");
                    for error in &rollback_errors {
                        eprintln!("  - {error}");
                    }
                }
                return Err(RecoveryError::RollbackFailed {
                    message: format!(
                        "backup restoration error and {} rollback errors",
                        rollback_errors.len()
                    ),
                });
            }
        }

        let _ = wal_manager.cleanup().await;

        Ok(())
    }

    async fn rollback_wal_entry(&self, entry: &WalEntry) -> RecoveryResult<()> {
        match &entry.action {
            WalAction::CreateShortcut {
                shortcut_type,
                path,
            } => {
                if shortcut_type == "desktop" {
                    let _ = shortcuts::desktop::remove(&path.to_string_lossy()).await;
                } else if shortcut_type == "start_menu" {
                    let _ = shortcuts::start_menu::remove(
                        &self.lib_app.app.install_scope,
                        &self.lib_app.app.id,
                    )
                    .await;
                }
            }
            WalAction::CreateRegistry { .. } => {
                let _ = registry::remove(&self.lib_app.app.id, self.lib_app.app.install_scope);
            }
            WalAction::AddToPath { paths } => {
                let _ = path::remove(paths, &self.lib_app.app.install_scope);
            }
            WalAction::MoveDirectory { from, to } => {
                if to.exists() && !from.exists() {
                    let _ = atomic_fs::async_move_dir(to, from).await;
                }
            }
            _ => {}
        }
        Ok(())
    }

    async fn recover_from_operation_status(
        lib_app: &LibraryApp,
        status: &OperationStatus,
    ) -> RecoveryResult<RecoveryAction> {
        eprintln!("Recovering from operation status: {status:?}");

        let recovery_manager = RecoveryManager::new(lib_app.clone());
        let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");

        if !backup_manifest_path.exists() {
            eprintln!("No backup manifest found, clearing operation status");
            let mut cleaned_app = lib_app.clone();
            cleaned_app.app.operation_status = None;
            let _ = cleaned_app.update_manifest().await;
            return Ok(RecoveryAction::StatusCleared);
        }

        match status {
            OperationStatus::Installing => {
                eprintln!("Detected incomplete installation, executing rollback");
                match recovery_manager.rollback_failed_install().await {
                    Ok(()) => {
                        eprintln!("Rollback completed successfully");
                        Ok(RecoveryAction::RolledBack)
                    }
                    Err(e) => {
                        eprintln!("Rollback failed: {e:?}, attempting full restore");
                        recovery_manager.restore_from_backup().await?;
                        Ok(RecoveryAction::Restored)
                    }
                }
            }
            OperationStatus::Uninstalling
            | OperationStatus::Updating
            | OperationStatus::Repairing
            | OperationStatus::Modifying
            | OperationStatus::Reinstalling => {
                eprintln!("Detected incomplete operation, restoring from backup");
                recovery_manager.restore_from_backup().await?;
                Ok(RecoveryAction::Restored)
            }
        }
    }

    async fn rollback_failed_install(&self) -> RecoveryResult<()> {
        let mut transaction = Transaction::new(self.lib_app.clone())
            .await
            .map_err(RecoveryError::CreateTransaction)?;
        transaction.disable_cleanup_on_drop();

        if self.lib_app.backup_path.join("contents").exists() {
            if self.lib_app.contents_path.exists() {
                let _ = atomic_fs::delete_dir(&self.lib_app.contents_path);
            }
            let _ = atomic_fs::async_move_dir(
                &self.lib_app.backup_path.join("contents"),
                &self.lib_app.contents_path,
            )
            .await;
        }

        if self.lib_app.app.exe_path.is_some() {
            transaction.add_task(Task::RemoveDesktopShortcut);
            transaction.add_task(Task::RemoveStartMenuShortcut);
            transaction.add_task(Task::RemoveRegistry);
        }

        if let Some(path) = &self.lib_app.app.config.path_entries {
            transaction.add_task(Task::RemoveFromPath {
                paths: path.clone(),
            });
        }

        if !self.lib_app.backup_path.join("contents").exists() && self.lib_app.install_path.exists()
        {
            transaction.add_task(Task::RemoveInstallPath);
        }

        transaction.add_task(Task::CleanupBackup);

        let _ = transaction.execute().await;
        transaction.commit();

        Ok(())
    }

    async fn restore_from_backup(&self) -> RecoveryResult<()> {
        let backup_manifest_path = self.lib_app.backup_path.join("manifest_backup.json");

        if !backup_manifest_path.exists() {
            return Err(RecoveryError::NoBackupManifest);
        }

        let backup_content = tokio::fs::read_to_string(&backup_manifest_path)
            .await
            .map_err(RecoveryError::ReadManifest)?;
        let old_app: App = serde_json::from_str(&backup_content)
            .map_err(RecoveryError::ParseManifest)?;
        let restored_lib_app = LibraryApp::from(old_app, &self.lib_app.library_path)
            .map_err(|e| RecoveryError::CreateLibraryApp(e.into()))?;

        let integrity_manifest_path = self.lib_app.backup_path.join("backup_manifest.json");
        if integrity_manifest_path.exists() {
            let mut backup_manifest = BackupManifest::load(&integrity_manifest_path)
                .await
                .map_err(RecoveryError::LoadManifest)?;
            if !backup_manifest
                .verify(&self.lib_app.backup_path)
                .await
                .map_err(RecoveryError::VerifyBackup)?
            {
                eprintln!(
                    "Warning: Backup integrity verification failed, but attempting restore anyway"
                );
            }
        }

        if restored_lib_app.app.exe_path.is_some() {
            let _ = shortcuts::desktop::remove(&restored_lib_app.app.info.name).await;
            let _ = shortcuts::start_menu::remove(
                &restored_lib_app.app.install_scope,
                &restored_lib_app.app.id,
            )
            .await;
            let _ = registry::remove(&restored_lib_app.app.id, restored_lib_app.app.install_scope);
        }

        if let Some(path) = &restored_lib_app.app.config.path_entries {
            let _ = path::remove(path, &restored_lib_app.app.install_scope);
        }

        let mut transaction = Transaction::new(restored_lib_app.clone())
            .await
            .map_err(RecoveryError::CreateTransaction)?;
        transaction.disable_cleanup_on_drop();

        if self.lib_app.backup_path.join("contents").exists() {
            if self.lib_app.contents_path.exists() {
                let _ = atomic_fs::delete_dir(&self.lib_app.contents_path);
            }
            let _ = atomic_fs::async_move_dir(
                &self.lib_app.backup_path.join("contents"),
                &self.lib_app.contents_path,
            )
            .await;
        }

        if restored_lib_app.app.exe_path.is_some() {
            if restored_lib_app.app.config.desktop_shortcut {
                transaction.add_task(Task::CreateDesktopShortcut);
            }

            if restored_lib_app.app.config.start_menu_shortcut {
                transaction.add_task(Task::CreateStartMenuShortcut);
            }

            if restored_lib_app.app.config.registry_key {
                transaction.add_task(Task::CreateRegistry);
            }
        }

        if let Some(path) = &restored_lib_app.app.config.path_entries {
            transaction.add_task(Task::AddToPath {
                paths: path.clone(),
            });
        }

        transaction.add_task(Task::UpdateOperationStatus(None));
        transaction.add_task(Task::UpdateManifest);
        transaction.add_task(Task::CleanupBackup);

        let _ = transaction.execute().await;
        transaction.commit();

        Ok(())
    }

    pub(crate) async fn cleanup_temp_and_backup(&self) -> RecoveryResult<()> {
        let _ = folder::clean(&self.lib_app.temp_path).await;

        if !self
            .lib_app
            .backup_path
            .join("manifest_backup.json")
            .exists()
        {
            let _ = folder::clean(&self.lib_app.backup_path).await;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub(crate) enum RecoveryAction {
    None,
    CleanupOnly,
    StatusCleared,
    RolledBack,
    Restored,
    Replayed,
}
