use mslnk::ShellLink;

use super::utils::*;
use crate::{
    core::library::{App, OperationStatus},
    prelude::*,
};

pub(crate) struct Transaction {
    tasks: Vec<Task>,
    backup_data: TransactionBackup,
    lib_app: LibraryApp,
    committed: bool,
}

#[derive(Default)]
struct TransactionBackup {
    manifest: Option<String>,
    contents_backed_up: bool,
    desktop_shortcut_existed: bool,
    start_menu_shortcut_existed: bool,
    registry_existed: bool,
    path_entries: Option<Vec<PathBuf>>,
}

#[derive(Clone)]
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
        ensure_clean_dir(&lib_app.backup_path).await?;

        Ok(Transaction {
            tasks: Vec::new(),
            backup_data: TransactionBackup::default(),
            lib_app,
            committed: false,
        })
    }

    pub(crate) fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
    }

    pub(crate) async fn execute(&mut self) -> Result<()> {
        let task_count = self.tasks.len();
        for index in 0..task_count {
            if let Err(e) = self.execute_task(index).await {
                self.rollback_to(index).await;
                return Err(e);
            }
        }
        Ok(())
    }

    async fn execute_task(&mut self, index: usize) -> Result<()> {
        let task = self.tasks[index].clone();
        match task {
            Task::UpdateOperationStatus(status) => {
                self.lib_app.app.operation_status = status.clone();
                self.lib_app.update_manifest().await?;
            }

            Task::BackupManifest => {
                self.backup_data.manifest = Some(serde_json::to_string_pretty(&self.lib_app.app)?);
                let backup_manifest_path = self.lib_app.backup_path.join("manifest_backup.json");
                fs::write(
                    &backup_manifest_path,
                    self.backup_data.manifest.as_ref().unwrap(),
                )
                .await?;
            }

            Task::BackupContents => {
                if self.lib_app.contents_path.exists() {
                    copy_dir_recursive(
                        self.lib_app.contents_path.clone(),
                        self.lib_app.backup_path.join("contents"),
                    )
                    .await?;
                    self.backup_data.contents_backed_up = true;
                }
            }

            Task::RemoveContents => {
                if self.lib_app.contents_path.exists() {
                    fs::remove_dir_all(&self.lib_app.contents_path).await?;
                }
            }

            Task::MoveToContents { from } => {
                if self.lib_app.contents_path.exists() {
                    fs::remove_dir_all(&self.lib_app.contents_path).await?;
                }
                fs::rename(from, &self.lib_app.contents_path).await?;
            }

            Task::CopyDirRecursive { from, to } => {
                copy_dir_recursive(from.clone(), to.clone()).await?;
            }

            Task::RemoveDesktopShortcut => {
                self.backup_data.desktop_shortcut_existed = true;
                remove_desktop_shortcut(&self.lib_app.app.info.name).await?;
            }

            Task::RemoveStartMenuShortcut => {
                self.backup_data.start_menu_shortcut_existed = true;
                remove_start_menu_shortcut(&self.lib_app.app.install_scope, &self.lib_app.app.id)
                    .await?;
            }

            Task::RemoveRegistry => {
                self.backup_data.registry_existed = true;
                remove_registry_entries(&self.lib_app.app.id, &self.lib_app.app.install_scope)?;
            }

            Task::CreateDesktopShortcut => {
                if let Some(exe_path) = &self.lib_app.app.exe_path {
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
                if let Some(exe_path) = &self.lib_app.app.exe_path {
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
                create_registry_entries(&self.lib_app.app, &self.lib_app.contents_path)?;
            }

            Task::RemoveFromPath { paths } => {
                self.backup_data.path_entries = Some(paths.clone());
                remove_from_path(&paths, &self.lib_app.app.install_scope)?;
            }

            Task::AddToPath { paths } => {
                add_to_path(&paths, &self.lib_app.app.install_scope)?;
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
            }
        }
        Ok(())
    }

    async fn rollback_to(&mut self, failed_index: usize) {
        for index in (0..failed_index).rev() {
            let _ = self.rollback_task(index).await;
        }

        if self.backup_data.contents_backed_up {
            if self.lib_app.contents_path.exists() {
                let _ = fs::remove_dir_all(&self.lib_app.contents_path).await;
            }
            let _ = fs::rename(
                &self.lib_app.backup_path.join("contents"),
                &self.lib_app.contents_path,
            )
            .await;
        }

        if let Some(ref manifest_json) = self.backup_data.manifest
            && let Ok(app) = serde_json::from_str::<App>(manifest_json)
        {
            self.lib_app.app = app;
            let _ = self.lib_app.update_manifest().await;
        }

        let _ = cleanup_dir(&self.lib_app.backup_path).await;
        let _ = cleanup_dir(&self.lib_app.temp_path).await;
    }

    async fn rollback_task(&mut self, index: usize) -> Result<()> {
        let task = self.tasks[index].clone();
        match task {
            Task::CreateDesktopShortcut => {
                let _ = remove_desktop_shortcut(&self.lib_app.app.info.name).await;
            }

            Task::CreateStartMenuShortcut => {
                let _ = remove_start_menu_shortcut(
                    &self.lib_app.app.install_scope,
                    &self.lib_app.app.id,
                )
                .await;
            }

            Task::CreateRegistry => {
                let _ =
                    remove_registry_entries(&self.lib_app.app.id, &self.lib_app.app.install_scope);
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
                let _ = remove_from_path(&paths, &self.lib_app.app.install_scope);
            }

            Task::RemoveFromPath { .. } => {
                if let Some(ref paths) = self.backup_data.path_entries {
                    let _ = add_to_path(paths, &self.lib_app.app.install_scope);
                }
            }

            _ => {}
        }
        Ok(())
    }

    pub(crate) fn commit(mut self) {
        self.committed = true;
    }

    pub(crate) fn lib_app(&self) -> &LibraryApp {
        &self.lib_app
    }

    pub(crate) fn lib_app_mut(&mut self) -> &mut LibraryApp {
        &mut self.lib_app
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.committed {
            let lib_app = self.lib_app.clone();
            tokio::spawn(async move {
                let _ = cleanup_dir(&lib_app.backup_path).await;
                let _ = cleanup_dir(&lib_app.temp_path).await;
            });
        }
    }
}
