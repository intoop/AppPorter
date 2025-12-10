use mslnk::ShellLink;

use super::{super::utils::*, atomic::*, file_lock::FileLock, integrity::BackupManifest, wal::*};
use crate::{
    Context,
    core::library::{App, OperationStatus},
    prelude::*,
};

pub(crate) struct Transaction {
    tasks: Vec<Task>,
    backup_data: TransactionBackup,
    lib_app: LibraryApp,
    committed: bool,
    cleanup_on_drop: bool,
    wal_manager: WalManager,
    wal_log: Option<WalLog>,
    backup_manifest: Option<BackupManifest>,
}

#[derive(Default, Serialize, Deserialize, Clone)]
struct TransactionBackup {
    manifest: Option<String>,
    contents_backed_up: bool,
    desktop_shortcut_existed: bool,
    start_menu_shortcut_existed: bool,
    registry_existed: bool,
    path_entries: Option<Vec<PathBuf>>,
    moved_from: Option<PathBuf>,
    copied_pairs: Vec<(PathBuf, PathBuf)>,
    removed_contents: bool,
}

impl TransactionBackup {
    async fn save(&self, backup_path: &Path) -> Result<()> {
        let backup_state_path = backup_path.join("transaction_backup.json");
        let json = serde_json::to_string_pretty(self)?;
        write_and_sync(&backup_state_path, json.as_bytes()).await?;
        fsync_file(&backup_state_path).await?;
        Ok(())
    }

    async fn load(backup_path: &Path) -> Result<Option<Self>> {
        let backup_state_path = backup_path.join("transaction_backup.json");
        if !backup_state_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(&backup_state_path).await?;
        let backup: TransactionBackup = serde_json::from_str(&content)?;
        Ok(Some(backup))
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(crate) enum Task {
    UpdateOperationStatus(Option<OperationStatus>),
    BackupManifest,
    BackupContents,
    RemoveContents,
    MoveToContents { from: PathBuf },
    CopyDirRecursive { from: PathBuf, to: PathBuf },
    RemoveDesktopShortcut,
    RemoveStartMenuShortcut,
    RemoveRegistry,
    CreateDesktopShortcut,
    CreateStartMenuShortcut,
    CreateRegistry,
    RemoveFromPath { paths: Vec<PathBuf> },
    AddToPath { paths: Vec<PathBuf> },
    CleanupTemp,
    CleanupBackup,
    RemoveInstallPath,
    UpdateManifest,
}

impl Transaction {
    pub(crate) async fn new(lib_app: LibraryApp) -> Result<Self> {
        let backup_path = &lib_app.backup_path;
        let lock_path = lib_app.install_path.join(".operation.lock");

        let _lock = FileLock::try_acquire(lock_path, 30).await?;

        if backup_path.exists() {
            let manifest_backup = backup_path.join("manifest_backup.json");
            if !manifest_backup.exists() {
                cleanup_dir(backup_path).await?;
            }
        }

        fs::create_dir_all(backup_path).await?;

        let wal_manager = WalManager::new(backup_path.clone());

        if wal_manager.has_pending_operation().await {
            eprintln!(
                "Warning: Found incomplete operation. Cleaning up before starting new transaction."
            );
            let _ = wal_manager.cleanup().await;
            let _ = cleanup_dir(backup_path).await;
            fs::create_dir_all(backup_path).await?;
        }

        let backup_manifest = Some(BackupManifest::new(lib_app.app.id.clone()));

        let backup_data = TransactionBackup::load(backup_path)
            .await?
            .unwrap_or_default();

        let mut lib_app = lib_app;
        lib_app.refresh().await?;

        Ok(Transaction {
            tasks: Vec::new(),
            backup_data,
            lib_app,
            committed: false,
            cleanup_on_drop: true,
            wal_manager,
            wal_log: None,
            backup_manifest,
        })
    }

    pub(crate) fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
    }

    pub(crate) async fn abort(mut self) {
        if let Ok(Some(backup)) = TransactionBackup::load(&self.lib_app.backup_path).await {
            self.backup_data = backup;
        }

        if self.lib_app.app.operation_status.is_some() {
            self.lib_app.app.operation_status = None;
            let _ = self.lib_app.update_manifest().await;
        }

        if self.backup_data.contents_backed_up {
            if let Some(ref mut manifest) = self.backup_manifest
                && let Ok(is_valid) = manifest.verify(&self.lib_app.backup_path).await
                && !is_valid
            {
                eprintln!("Warning: Backup verification failed during abort");
            }

            if self.lib_app.contents_path.exists() {
                let _ = safe_remove_dir(&self.lib_app.contents_path).await;
            }
            let backup_contents = self.lib_app.backup_path.join("contents");
            if backup_contents.exists() {
                let _ = atomic_move_dir(backup_contents, self.lib_app.contents_path.clone()).await;
            }
        }

        if let Some(ref manifest_json) = self.backup_data.manifest
            && let Ok(app) = serde_json::from_str::<App>(manifest_json)
        {
            self.lib_app.app = app;
            let _ = self.lib_app.update_manifest().await;
        }

        let _ = cleanup_dir(&self.lib_app.temp_path).await;
        let _ = cleanup_dir(&self.lib_app.backup_path).await;

        let _ = self.wal_manager.cleanup().await;

        let lock_file = self.lib_app.install_path.join(".operation.lock");
        if lock_file.exists() {
            let _ = fs::remove_file(&lock_file).await;
        }

        self.committed = true;
        self.cleanup_on_drop = false;
    }

    pub(crate) async fn execute(&mut self) -> Result<()> {
        let required_space = estimate_operation_space_required(
            &self.lib_app.contents_path,
            self.backup_data.contents_backed_up,
        )
        .await
        .context("Failed to estimate required disk space for operation")?;

        if !check_disk_space(&self.lib_app.install_path, required_space)
            .await
            .context("Failed to check available disk space")?
        {
            return Err(err!(
                "Insufficient disk space. Required: {} MB",
                required_space / 1024 / 1024
            ));
        }

        let operation_type = self
            .lib_app
            .app
            .operation_status
            .as_ref()
            .map(|s| match s {
                OperationStatus::Installing => OperationType::Install,
                OperationStatus::Uninstalling => OperationType::Uninstall,
                OperationStatus::Updating => OperationType::Update,
                OperationStatus::Repairing => OperationType::Repair,
                OperationStatus::Modifying => OperationType::Modify,
                OperationStatus::Reinstalling => OperationType::Reinstall,
            })
            .unwrap_or(OperationType::Modify);

        let mut wal_log = self
            .wal_manager
            .start_operation(operation_type, self.lib_app.app.id.clone())
            .await
            .context("Failed to start WAL operation")?;

        for task in &self.tasks {
            let action = self.task_to_wal_action(task);
            if let Some(action) = action {
                wal_log.add_entry(action);
            }
        }

        self.wal_manager
            .save_log(&mut wal_log)
            .await
            .context("Failed to save initial WAL log")?;
        self.wal_log = Some(wal_log);

        let task_count = self.tasks.len();
        for index in 0..task_count {
            if let Some(ref mut wal) = self.wal_log {
                wal.update_entry_status(index as u32, WalStatus::InProgress);
                self.wal_manager.save_log(wal).await.with_context(|| {
                    format!("Failed to save WAL log for task {} (in-progress)", index)
                })?;
            }

            if let Err(e) = self.execute_task(index).await {
                if let Some(ref mut wal) = self.wal_log {
                    wal.update_entry_status(index as u32, WalStatus::Failed);
                    self.wal_manager.save_log(wal).await.with_context(|| {
                        format!("Failed to save WAL log for task {} (failed)", index)
                    })?;
                }

                self.backup_data
                    .save(&self.lib_app.backup_path)
                    .await
                    .context("Failed to save backup data before rollback")?;

                self.rollback_to(index).await;
                return Err(e);
            }

            if let Some(ref mut wal) = self.wal_log {
                wal.update_entry_status(index as u32, WalStatus::Completed);
                self.wal_manager.save_log(wal).await.with_context(|| {
                    format!("Failed to save WAL log for task {} (completed)", index)
                })?;
            }

            let task = &self.tasks[index];
            if matches!(
                task,
                Task::BackupManifest
                    | Task::BackupContents
                    | Task::MoveToContents { .. }
                    | Task::RemoveContents
            ) {
                self.backup_data
                    .save(&self.lib_app.backup_path)
                    .await
                    .with_context(|| format!("Failed to save backup data after task {}", index))?;
            }
        }
        Ok(())
    }

    fn task_to_wal_action(&self, task: &Task) -> Option<WalAction> {
        match task {
            Task::BackupManifest => Some(WalAction::BackupManifest {
                path: self.lib_app.backup_path.join("manifest_backup.json"),
            }),
            Task::BackupContents => Some(WalAction::BackupContents {
                from: self.lib_app.contents_path.clone(),
                to: self.lib_app.backup_path.join("contents"),
            }),
            Task::MoveToContents { from } => Some(WalAction::MoveDirectory {
                from: from.clone(),
                to: self.lib_app.contents_path.clone(),
            }),
            Task::CopyDirRecursive { from, to } => Some(WalAction::CopyDirectory {
                from: from.clone(),
                to: to.clone(),
            }),
            Task::RemoveContents => Some(WalAction::RemoveDirectory {
                path: self.lib_app.contents_path.clone(),
            }),
            Task::CreateDesktopShortcut => Some(WalAction::CreateShortcut {
                shortcut_type: "desktop".to_string(),
                path: PathBuf::from(&self.lib_app.app.info.name),
            }),
            Task::RemoveDesktopShortcut => Some(WalAction::RemoveShortcut {
                shortcut_type: "desktop".to_string(),
                path: PathBuf::from(&self.lib_app.app.info.name),
            }),
            Task::CreateStartMenuShortcut => Some(WalAction::CreateShortcut {
                shortcut_type: "start_menu".to_string(),
                path: self.lib_app.install_path.clone(),
            }),
            Task::RemoveStartMenuShortcut => Some(WalAction::RemoveShortcut {
                shortcut_type: "start_menu".to_string(),
                path: self.lib_app.install_path.clone(),
            }),
            Task::CreateRegistry => Some(WalAction::CreateRegistry {
                key: self.lib_app.app.id.clone(),
            }),
            Task::RemoveRegistry => Some(WalAction::RemoveRegistry {
                key: self.lib_app.app.id.clone(),
            }),
            Task::AddToPath { paths } => Some(WalAction::AddToPath {
                paths: paths.clone(),
            }),
            Task::RemoveFromPath { paths } => Some(WalAction::RemoveFromPath {
                paths: paths.clone(),
            }),
            Task::UpdateManifest => Some(WalAction::UpdateManifest {
                path: self.lib_app.install_path.join("manifest.json"),
            }),
            Task::UpdateOperationStatus(status) => Some(WalAction::UpdateOperationStatus {
                status: format!("{:?}", status),
            }),
            _ => None,
        }
    }

    async fn execute_task(&mut self, index: usize) -> Result<()> {
        let task = self.tasks[index].clone();

        if let Some(_action) = self.task_to_wal_action(&task) {
            if let Some(ref wal_log) = self.wal_log
                && let Some(entry) = wal_log.entries.get(index)
                && entry.status.is_safe_to_skip()
            {
                return Ok(());
            }

            if let Some(ref mut wal_log) = self.wal_log {
                wal_log.update_entry_status(index as u32, WalStatus::InProgress);
                self.wal_manager.save_log(wal_log).await?;
            }
        }

        match task {
            Task::UpdateOperationStatus(status) => {
                self.lib_app.app.operation_status = status.clone();
                self.lib_app.update_manifest().await?;
            }

            Task::BackupManifest => {
                self.backup_data.manifest = Some(serde_json::to_string_pretty(&self.lib_app.app)?);
                let backup_manifest_path = self.lib_app.backup_path.join("manifest_backup.json");
                write_and_sync(
                    &backup_manifest_path,
                    self.backup_data.manifest.as_ref().unwrap().as_bytes(),
                )
                .await?;
                fsync_file(&backup_manifest_path).await?;
                let _ = fsync_dir(&self.lib_app.backup_path).await;

                if let Some(ref mut manifest) = self.backup_manifest {
                    manifest
                        .add_manifest(&self.lib_app.install_path.join("manifest.json"))
                        .await?;
                }

                self.backup_data.save(&self.lib_app.backup_path).await?;
            }

            Task::BackupContents => {
                if self.lib_app.contents_path.exists() {
                    let backup_path = self.lib_app.backup_path.join("contents");

                    for retry in 0..3 {
                        match atomic_copy_dir(
                            self.lib_app.contents_path.clone(),
                            backup_path.clone(),
                        )
                        .await
                        {
                            Ok(_) => break,
                            Err(e) if retry < 2 => {
                                eprintln!(
                                    "Backup attempt {} failed: {}, retrying...",
                                    retry + 1,
                                    e
                                );
                                cleanup_dir(&backup_path).await?;
                                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                                continue;
                            }
                            Err(e) => return Err(e),
                        }
                    }

                    let _ = fsync_dir(&self.lib_app.backup_path).await;
                    self.backup_data.contents_backed_up = true;

                    if let Some(ref mut manifest) = self.backup_manifest {
                        manifest
                            .add_directory(&self.lib_app.contents_path, &self.lib_app.contents_path)
                            .await?;
                        manifest
                            .save(&self.lib_app.backup_path.join("backup_manifest.json"))
                            .await?;

                        for verify_retry in 0..3 {
                            match manifest.verify(&self.lib_app.backup_path).await {
                                Ok(true) => break,
                                Ok(false) if verify_retry < 2 => {
                                    eprintln!("Backup verification failed, retrying backup...");
                                    cleanup_dir(&backup_path).await?;
                                    atomic_copy_dir(
                                        self.lib_app.contents_path.clone(),
                                        backup_path.clone(),
                                    )
                                    .await?;
                                    manifest
                                        .add_directory(
                                            &self.lib_app.contents_path,
                                            &self.lib_app.contents_path,
                                        )
                                        .await?;
                                    continue;
                                }
                                Ok(false) => {
                                    return Err(err!(
                                        "Backup verification failed after 3 attempts"
                                    ));
                                }
                                Err(e) => return Err(e),
                            }
                        }
                    }

                    self.backup_data.save(&self.lib_app.backup_path).await?;
                }
            }

            Task::RemoveContents => {
                if self.lib_app.contents_path.exists() {
                    if !self.backup_data.contents_backed_up {
                        let backup_contents = self.lib_app.backup_path.join("contents_removed");
                        copy_dir_recursive(
                            self.lib_app.contents_path.clone(),
                            backup_contents.clone(),
                        )
                        .await?;
                        self.backup_data.removed_contents = true;
                        self.backup_data.save(&self.lib_app.backup_path).await?;
                    }
                    fs::remove_dir_all(&self.lib_app.contents_path).await?;
                }
            }

            Task::MoveToContents { from } => {
                if !from.exists() {
                    return Err(err!(
                        "Source path '{}' does not exist for MoveToContents",
                        from.display()
                    ));
                }

                if self.lib_app.contents_path.exists() {
                    let temp_old = self.lib_app.backup_path.join("contents_old_move");
                    let contents_clone = self.lib_app.contents_path.clone();
                    let temp_old_clone = temp_old.clone();
                    atomic_move_dir(contents_clone.clone(), temp_old.clone())
                        .await
                        .map_err(|e| {
                            err!(
                                "Failed to backup existing contents from {} to {}: {}",
                                contents_clone.display(),
                                temp_old_clone.display(),
                                e
                            )
                        })?;
                    let _ = fsync_dir(&self.lib_app.backup_path).await;
                }

                self.backup_data.moved_from = Some(from.clone());
                self.backup_data.save(&self.lib_app.backup_path).await?;

                let from_clone = from.clone();
                let contents_clone = self.lib_app.contents_path.clone();
                if let Err(e) = atomic_move_dir(from.clone(), self.lib_app.contents_path.clone())
                    .await
                    .map_err(|e| {
                        err!(
                            "Failed to move from {} to {}: {}",
                            from_clone.display(),
                            contents_clone.display(),
                            e
                        )
                    })
                {
                    if self.lib_app.backup_path.join("contents_old_move").exists() {
                        let _ = atomic_move_dir(
                            self.lib_app.backup_path.join("contents_old_move"),
                            self.lib_app.contents_path.clone(),
                        )
                        .await;
                    }
                    return Err(e);
                }

                let _ = fsync_dir(
                    self.lib_app
                        .contents_path
                        .parent()
                        .unwrap_or(&self.lib_app.install_path),
                )
                .await;

                if self.lib_app.backup_path.join("contents_old_move").exists() {
                    let _ =
                        safe_remove_dir(&self.lib_app.backup_path.join("contents_old_move")).await;
                }
            }

            Task::CopyDirRecursive { from, to } => {
                atomic_copy_dir(from.clone(), to.clone()).await?;
                if let Some(parent) = to.parent() {
                    let _ = fsync_dir(parent).await;
                }
                self.backup_data.copied_pairs.push((from, to));
            }

            Task::RemoveDesktopShortcut => {
                self.backup_data.desktop_shortcut_existed = true;
                self.backup_data.save(&self.lib_app.backup_path).await?;
                remove_desktop_shortcut(&self.lib_app.app.info.name).await?;
            }

            Task::RemoveStartMenuShortcut => {
                self.backup_data.start_menu_shortcut_existed = true;
                self.backup_data.save(&self.lib_app.backup_path).await?;
                remove_start_menu_shortcut(&self.lib_app.app.install_scope, &self.lib_app.app.id)
                    .await?;
            }

            Task::RemoveRegistry => {
                if let Ok(backup_values) =
                    backup_registry_values(&self.lib_app.app.id, &self.lib_app.app.install_scope)
                {
                    let backup_path = self.lib_app.backup_path.join("registry_backup.json");
                    let _ = write_and_sync(
                        &backup_path,
                        serde_json::to_string_pretty(&backup_values)?.as_bytes(),
                    )
                    .await;
                    self.backup_data.registry_existed = true;
                }
                self.backup_data.save(&self.lib_app.backup_path).await?;
                remove_registry_entries(&self.lib_app.app.id, &self.lib_app.app.install_scope)?;
            }

            Task::CreateDesktopShortcut => {
                if let Some(exe_path) = &self.lib_app.app.exe_path
                    && !desktop_shortcut_exists(&self.lib_app.app.info.name)
                {
                    let _ = remove_desktop_shortcut(&self.lib_app.app.info.name).await;

                    let mut shell_link = ShellLink::new(self.lib_app.contents_path.join(exe_path))?;
                    if self.lib_app.app.config.custom_icon
                        && let Some(icon) = &self.lib_app.app.info.icon
                    {
                        let icon_path =
                            convert_base64_to_ico(icon, &self.lib_app.install_path).await?;
                        shell_link.set_icon_location(Some(icon_path));
                    }
                    create_desktop_shortcut(&shell_link, &self.lib_app.app.info.name)?;
                }
            }

            Task::CreateStartMenuShortcut => {
                if let Some(exe_path) = &self.lib_app.app.exe_path
                    && !start_menu_shortcut_exists(
                        &self.lib_app.app.install_scope,
                        &self.lib_app.app.id,
                        &self.lib_app.app.info.name,
                    )
                    .await?
                {
                    let _ = remove_start_menu_shortcut(
                        &self.lib_app.app.install_scope,
                        &self.lib_app.app.id,
                    )
                    .await;

                    let mut shell_link = ShellLink::new(self.lib_app.contents_path.join(exe_path))?;
                    if self.lib_app.app.config.custom_icon
                        && let Some(icon) = &self.lib_app.app.info.icon
                    {
                        let icon_path =
                            convert_base64_to_ico(icon, &self.lib_app.install_path).await?;
                        shell_link.set_icon_location(Some(icon_path));
                    }
                    create_start_menu_shortcut(
                        &shell_link,
                        &self.lib_app.app.install_scope,
                        &self.lib_app.app.id,
                        &self.lib_app.app.info.name,
                    )
                    .await?;
                }
            }

            Task::CreateRegistry => {
                if !registry_exists(&self.lib_app.app.id, &self.lib_app.app.install_scope) {
                    create_registry_entries(&self.lib_app.app, &self.lib_app.contents_path)?;
                } else {
                    let _ = remove_registry_entries(
                        &self.lib_app.app.id,
                        &self.lib_app.app.install_scope,
                    );
                    create_registry_entries(&self.lib_app.app, &self.lib_app.contents_path)?;
                }
            }

            Task::RemoveFromPath { paths } => {
                self.backup_data.path_entries = Some(paths.clone());
                self.backup_data.save(&self.lib_app.backup_path).await?;
                remove_from_path(&paths, &self.lib_app.app.install_scope)?;
            }

            Task::AddToPath { paths } => {
                if !is_in_path(&paths, &self.lib_app.app.install_scope)? {
                    add_to_path(&paths, &self.lib_app.app.install_scope)?;
                }
            }

            Task::CleanupTemp => {
                cleanup_dir(&self.lib_app.temp_path).await?;
            }

            Task::CleanupBackup => {
                cleanup_dir(&self.lib_app.backup_path).await?;
            }

            Task::RemoveInstallPath => {
                if self.lib_app.install_path.exists() {
                    fs::remove_dir_all(&self.lib_app.install_path).await?;
                }
            }

            Task::UpdateManifest => {
                self.lib_app.update_manifest().await?;
                let _ = fsync_dir(&self.lib_app.install_path).await;
            }
        }

        let task_ref = &self.tasks[index];
        if let Some(_action) = self.task_to_wal_action(task_ref)
            && let Some(ref mut wal_log) = self.wal_log
            && let Some(entry) = wal_log
                .entries
                .iter_mut()
                .find(|e| e.sequence == index as u32)
            && entry.status == WalStatus::InProgress
        {
            entry.status = WalStatus::Completed;
            entry.timestamp = chrono::Utc::now().to_rfc3339();
        }

        Ok(())
    }

    async fn rollback_to(&mut self, failed_index: usize) {
        let mut rollback_errors: Vec<String> = Vec::new();

        if let Ok(Some(backup)) = TransactionBackup::load(&self.lib_app.backup_path).await {
            self.backup_data = backup;
        }

        for index in (0..failed_index).rev() {
            if let Some(ref mut wal) = self.wal_log {
                wal.update_entry_status(index as u32, WalStatus::RolledBack);
                let _ = self.wal_manager.save_log(wal).await;
            }

            if let Err(e) = self.rollback_task(index).await {
                let task_name = match self.tasks.get(index) {
                    Some(Task::UpdateOperationStatus(_)) => "UpdateOperationStatus",
                    Some(Task::BackupManifest) => "BackupManifest",
                    Some(Task::BackupContents) => "BackupContents",
                    Some(Task::RemoveContents) => "RemoveContents",
                    Some(Task::MoveToContents { .. }) => "MoveToContents",
                    Some(Task::CopyDirRecursive { .. }) => "CopyDirRecursive",
                    Some(Task::RemoveDesktopShortcut) => "RemoveDesktopShortcut",
                    Some(Task::RemoveStartMenuShortcut) => "RemoveStartMenuShortcut",
                    Some(Task::RemoveRegistry) => "RemoveRegistry",
                    Some(Task::CreateDesktopShortcut) => "CreateDesktopShortcut",
                    Some(Task::CreateStartMenuShortcut) => "CreateStartMenuShortcut",
                    Some(Task::CreateRegistry) => "CreateRegistry",
                    Some(Task::RemoveFromPath { .. }) => "RemoveFromPath",
                    Some(Task::AddToPath { .. }) => "AddToPath",
                    Some(Task::CleanupTemp) => "CleanupTemp",
                    Some(Task::CleanupBackup) => "CleanupBackup",
                    Some(Task::RemoveInstallPath) => "RemoveInstallPath",
                    Some(Task::UpdateManifest) => "UpdateManifest",
                    None => "Unknown",
                };
                let error_msg = format!("Rollback task {} ({}) failed: {}", index, task_name, e);
                eprintln!("{}", error_msg);
                rollback_errors.push(error_msg);
            }
        }

        if !rollback_errors.is_empty() {
            eprintln!(
                "Rollback encountered {} errors, attempting full restore from backup",
                rollback_errors.len()
            );

            if let Err(e) = self.restore_from_backup_internal().await {
                eprintln!("CRITICAL: Full restore from backup also failed: {}", e);
                eprintln!("System may be in inconsistent state. Manual intervention required.");
                eprintln!("Backup location: {:?}", self.lib_app.backup_path);

                let error_log_path = self.lib_app.backup_path.join("rollback_errors.log");
                let error_log = format!(
                    "Rollback errors:\n{}\n\nRestore error:\n{}",
                    rollback_errors.join("\n"),
                    e
                );
                let _ = fs::write(&error_log_path, error_log).await;
            }
        }

        if self.backup_data.removed_contents {
            let backup_removed = self.lib_app.backup_path.join("contents_removed");
            if backup_removed.exists() {
                if self.lib_app.contents_path.exists() {
                    let _ = safe_remove_dir(&self.lib_app.contents_path).await;
                }
                if let Err(e) =
                    atomic_move_dir(backup_removed, self.lib_app.contents_path.clone()).await
                {
                    eprintln!("Failed to restore removed contents: {:?}", e);
                }
            }
        }

        if self.backup_data.contents_backed_up {
            if let Some(ref mut manifest) = self.backup_manifest
                && let Ok(is_valid) = manifest.verify(&self.lib_app.backup_path).await
                && !is_valid
            {
                eprintln!("Warning: Backup verification failed during rollback");
            }

            if self.lib_app.contents_path.exists() {
                let _ = safe_remove_dir(&self.lib_app.contents_path).await;
            }
            if let Err(e) = atomic_move_dir(
                self.lib_app.backup_path.join("contents"),
                self.lib_app.contents_path.clone(),
            )
            .await
            {
                eprintln!("Failed to restore backed up contents: {:?}", e);
            }
        }

        let old_move = self.lib_app.backup_path.join("contents_old_move");
        if old_move.exists() {
            if self.lib_app.contents_path.exists() {
                let _ = safe_remove_dir(&self.lib_app.contents_path).await;
            }
            if let Err(e) = fs::rename(&old_move, &self.lib_app.contents_path).await {
                eprintln!("Failed to restore old move: {:?}", e);
            }
        }

        if let Some(ref manifest_json) = self.backup_data.manifest
            && let Ok(app) = serde_json::from_str::<App>(manifest_json)
        {
            self.lib_app.app = app;
            if let Err(e) = self.lib_app.update_manifest().await {
                eprintln!("Failed to restore manifest: {:?}", e);
            }
        }

        let _ = cleanup_dir(&self.lib_app.backup_path).await;
        let _ = cleanup_dir(&self.lib_app.temp_path).await;
    }

    async fn rollback_task(&mut self, index: usize) -> Result<()> {
        let task = self.tasks[index].clone();
        match task {
            Task::CreateDesktopShortcut => {
                if let Err(e) = remove_desktop_shortcut(&self.lib_app.app.info.name).await {
                    eprintln!("Failed to rollback desktop shortcut creation: {:?}", e);
                }
            }

            Task::CreateStartMenuShortcut => {
                if let Err(e) = remove_start_menu_shortcut(
                    &self.lib_app.app.install_scope,
                    &self.lib_app.app.id,
                )
                .await
                {
                    eprintln!("Failed to rollback start menu shortcut creation: {:?}", e);
                }
            }

            Task::CreateRegistry => {
                if let Err(e) =
                    remove_registry_entries(&self.lib_app.app.id, &self.lib_app.app.install_scope)
                {
                    eprintln!("Failed to rollback registry creation: {:?}", e);
                }
            }

            Task::RemoveDesktopShortcut => {
                if self.backup_data.desktop_shortcut_existed
                    && let Some(exe_path) = &self.lib_app.app.exe_path
                {
                    let mut shell_link = ShellLink::new(self.lib_app.contents_path.join(exe_path))?;
                    if self.lib_app.app.config.custom_icon
                        && let Some(icon) = &self.lib_app.app.info.icon
                    {
                        let icon_path =
                            convert_base64_to_ico(icon, &self.lib_app.install_path).await?;
                        shell_link.set_icon_location(Some(icon_path));
                    }
                    let _ = create_desktop_shortcut(&shell_link, &self.lib_app.app.info.name);
                }
            }

            Task::RemoveStartMenuShortcut => {
                if self.backup_data.start_menu_shortcut_existed
                    && let Some(exe_path) = &self.lib_app.app.exe_path
                {
                    let mut shell_link = ShellLink::new(self.lib_app.contents_path.join(exe_path))?;
                    if self.lib_app.app.config.custom_icon
                        && let Some(icon) = &self.lib_app.app.info.icon
                    {
                        let icon_path =
                            convert_base64_to_ico(icon, &self.lib_app.install_path).await?;
                        shell_link.set_icon_location(Some(icon_path));
                    }
                    let _ = create_start_menu_shortcut(
                        &shell_link,
                        &self.lib_app.app.install_scope,
                        &self.lib_app.app.id,
                        &self.lib_app.app.info.name,
                    )
                    .await;
                }
            }

            Task::RemoveRegistry => {
                if self.backup_data.registry_existed {
                    let _ = create_registry_entries(&self.lib_app.app, &self.lib_app.contents_path);
                }
            }

            Task::AddToPath { paths } => {
                if let Err(e) = remove_from_path(&paths, &self.lib_app.app.install_scope) {
                    eprintln!("Failed to rollback PATH addition: {:?}", e);
                }
            }

            Task::RemoveFromPath { .. } => {
                if let Some(ref paths) = self.backup_data.path_entries
                    && let Err(e) = add_to_path(paths, &self.lib_app.app.install_scope)
                {
                    eprintln!("Failed to rollback PATH removal: {:?}", e);
                }
            }

            Task::MoveToContents { .. } => {
                if self.lib_app.contents_path.exists() {
                    let _ = safe_remove_dir(&self.lib_app.contents_path).await;
                }
                if let Some(ref from) = self.backup_data.moved_from
                    && self.lib_app.temp_path.exists()
                    && from.starts_with(&self.lib_app.temp_path)
                    && let Err(e) = ensure_clean_dir(&self.lib_app.temp_path).await
                {
                    eprintln!("Failed to clean temp dir during rollback: {:?}", e);
                }
                let old_move = self.lib_app.backup_path.join("contents_old_move");
                if old_move.exists()
                    && let Err(e) = fs::rename(&old_move, &self.lib_app.contents_path).await
                {
                    eprintln!("Failed to restore old move during rollback: {:?}", e);
                }
            }

            Task::CopyDirRecursive { to, .. } => {
                if to.exists()
                    && let Err(e) = safe_remove_dir(&to).await
                {
                    eprintln!("Failed to remove copied directory during rollback: {:?}", e);
                }
            }

            Task::RemoveContents => {
                if self.backup_data.removed_contents {
                    let backup_removed = self.lib_app.backup_path.join("contents_removed");
                    if backup_removed.exists() {
                        if self.lib_app.contents_path.exists() {
                            let _ = safe_remove_dir(&self.lib_app.contents_path).await;
                        }
                        if let Err(e) =
                            atomic_move_dir(backup_removed, self.lib_app.contents_path.clone())
                                .await
                        {
                            eprintln!(
                                "Failed to restore removed contents during rollback: {:?}",
                                e
                            );
                        }
                    }
                }
            }

            _ => {}
        }
        Ok(())
    }

    pub(crate) fn commit(mut self) {
        self.committed = true;
        self.cleanup_on_drop = false;

        let backup_path = self.lib_app.backup_path.clone();
        tokio::spawn(async move {
            let wal_manager = WalManager::new(backup_path.clone());
            let _ = wal_manager.cleanup().await;

            let backup_state_path = backup_path.join("transaction_backup.json");
            if backup_state_path.exists() {
                let _ = fs::remove_file(&backup_state_path).await;
            }
        });
    }

    pub(crate) fn disable_cleanup_on_drop(&mut self) {
        self.cleanup_on_drop = false;
    }

    pub(crate) fn lib_app(&self) -> &LibraryApp {
        &self.lib_app
    }

    pub(crate) fn lib_app_mut(&mut self) -> &mut LibraryApp {
        &mut self.lib_app
    }

    async fn restore_from_backup_internal(&mut self) -> Result<()> {
        let backup_contents = self.lib_app.backup_path.join("contents");

        if backup_contents.exists() {
            if self.lib_app.contents_path.exists() {
                let temp_current = self.lib_app.backup_path.join("contents_corrupted");
                let _ =
                    safe_move_dir(self.lib_app.contents_path.clone(), temp_current.clone()).await;
            }

            atomic_copy_dir(backup_contents.clone(), self.lib_app.contents_path.clone()).await?;
        }

        let backup_manifest_path = self.lib_app.backup_path.join("manifest_backup.json");
        if backup_manifest_path.exists() {
            let manifest_content = fs::read_to_string(&backup_manifest_path).await?;
            self.lib_app.app = serde_json::from_str(&manifest_content)?;
            self.lib_app.update_manifest().await?;
        }

        Ok(())
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if self.cleanup_on_drop && !self.committed {
            let backup_path = self.lib_app.backup_path.clone();
            let temp_path = self.lib_app.temp_path.clone();
            let lib_app = self.lib_app.clone();
            let wal_path = self.lib_app.install_path.join(".wal");

            eprintln!(
                "Warning: Transaction dropped without commit for app {}. Attempting emergency cleanup.",
                lib_app.app.id
            );

            tokio::spawn(async move {
                if let Err(e) = cleanup_dir(&backup_path).await {
                    eprintln!("Emergency cleanup failed for backup: {:?}", e);
                }
                if let Err(e) = cleanup_dir(&temp_path).await {
                    eprintln!("Emergency cleanup failed for temp: {:?}", e);
                }

                if wal_path.exists()
                    && let Err(e) = fs::remove_file(&wal_path).await
                {
                    eprintln!("Emergency cleanup failed for WAL: {:?}", e);
                }

                let lock_file = lib_app.install_path.join(".operation.lock");
                if lock_file.exists() {
                    let _ = fs::remove_file(&lock_file).await;
                }
            });
        }
    }
}
