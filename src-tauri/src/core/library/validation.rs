use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::{
    core::{
        commands::{
            transaction::{Task, Transaction},
            utils::*,
        },
        library::{App, AppValidationStatus, InstallScope, OperationStatus},
    },
    prelude::*,
};

impl Library {
    pub(crate) async fn validate_installs(&mut self) -> Result<()> {
        for lib_app in &mut **self {
            let mut app_data = lib_app.app.clone();

            let files_exist = if let Some(exe_path) = &app_data.exe_path {
                fs::try_exists(&lib_app.contents_path.join(exe_path))
                    .await
                    .unwrap_or(false)
            } else {
                true
            } && if let Some(entries) = &app_data.config.path_entries {
                let mut all = true;
                for entry in entries {
                    match fs::read_dir(entry).await {
                        Ok(mut dir) => match dir.next_entry().await {
                            Ok(Some(_)) => {}
                            _ => {
                                all = false;
                                break;
                            }
                        },
                        Err(_) => {
                            all = false;
                            break;
                        }
                    }
                }
                all
            } else {
                true
            };

            let registry_exist = if app_data.config.registry_key {
                let key = match app_data.install_scope {
                    InstallScope::CurrentUser => windows_registry::CURRENT_USER.open(format!(
                        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
                        app_data.id
                    )),
                    InstallScope::AllUsers => windows_registry::LOCAL_MACHINE.open(format!(
                        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
                        app_data.id
                    )),
                };

                key.and_then(|key| key.get_string("Comments"))
                    .is_ok_and(|v| v == "Installed with AppPorter")
            } else {
                true
            };

            let path_entries_exist = if let Some(entries) = &app_data.config.path_entries {
                let (key, path_key) = match app_data.install_scope {
                    InstallScope::CurrentUser => (CURRENT_USER.create("Environment")?, "Path"),
                    InstallScope::AllUsers => (
                        LOCAL_MACHINE.create(
                            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
                        )?,
                        "path",
                    ),
                };

                let current_path = key.get_string(path_key)?;

                entries.iter().all(|p| {
                    current_path
                        .split(';')
                        .any(|entry| entry.trim() == p.to_string_lossy().trim())
                })
            } else {
                true
            };

            app_data.validation_status = AppValidationStatus {
                files_exist,
                registry_exist,
                path_entries_exist,
            };

            fs::write(
                lib_app
                    .library_path
                    .join(&app_data.id)
                    .join("manifest.json"),
                serde_json::to_string_pretty(&app_data)?,
            )
            .await?;

            lib_app.app = app_data;
        }
        Ok(())
    }

    pub(crate) async fn clean_failed_operations(&mut self) -> Result<()> {
        for lib_app in &**self {
            let lock_file = lib_app.install_path.join(".operation.lock");
            if lock_file.exists() {
                let _ = fs::remove_file(&lock_file).await;
            }

            if let Some(operation_status) = &lib_app.app.operation_status {
                match operation_status {
                    OperationStatus::Installing => {
                        clean_failed_install_with_transaction(lib_app).await;
                    }
                    OperationStatus::Uninstalling
                    | OperationStatus::Modifying
                    | OperationStatus::Reinstalling => {
                        restore_from_manifest_backup_with_transaction(lib_app).await;
                    }
                    OperationStatus::Updating => {
                        restore_from_manifest_backup_with_transaction(lib_app).await;
                    }
                    OperationStatus::Repairing => {
                        restore_from_manifest_backup_minimal_with_transaction(lib_app).await;
                    }
                }
            }

            let _ = cleanup_dir(&lib_app.temp_path).await;
            let _ = cleanup_dir(&lib_app.backup_path).await;
        }

        Ok(())
    }
}

async fn restore_from_manifest_backup_with_transaction(lib_app: &LibraryApp) {
    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    if backup_manifest_path.exists()
        && let Ok(backup_content) = fs::read_to_string(&backup_manifest_path).await
        && let Ok(old_app) = serde_json::from_str::<App>(&backup_content)
        && let Ok(restored_lib_app) = LibraryApp::from(old_app, &lib_app.library_path).await
        && let Ok(mut transaction) = Transaction::new(restored_lib_app.clone()).await
    {
        transaction.disable_cleanup_on_drop();

        if lib_app.backup_path.join("contents").exists() {
            if lib_app.contents_path.exists() {
                let _ = fs::remove_dir_all(&lib_app.contents_path).await;
            }
            let _ = safe_move_dir(
                lib_app.backup_path.join("contents"),
                lib_app.contents_path.clone(),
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
    }
}

async fn restore_from_manifest_backup_minimal_with_transaction(lib_app: &LibraryApp) {
    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    if backup_manifest_path.exists()
        && let Ok(backup_content) = fs::read_to_string(&backup_manifest_path).await
        && let Ok(old_app) = serde_json::from_str::<App>(&backup_content)
        && let Ok(restored_lib_app) = LibraryApp::from(old_app, &lib_app.library_path).await
        && let Ok(mut transaction) = Transaction::new(restored_lib_app.clone()).await
    {
        transaction.disable_cleanup_on_drop();

        transaction.add_task(Task::UpdateOperationStatus(None));
        transaction.add_task(Task::UpdateManifest);
        transaction.add_task(Task::CleanupBackup);

        let _ = transaction.execute().await;
        transaction.commit();
    }
}

async fn clean_failed_install_with_transaction(lib_app: &LibraryApp) {
    if let Ok(mut transaction) = Transaction::new(lib_app.clone()).await {
        transaction.disable_cleanup_on_drop();

        if lib_app.backup_path.join("contents").exists() {
            if lib_app.contents_path.exists() {
                let _ = fs::remove_dir_all(&lib_app.contents_path).await;
            }
            let _ = safe_move_dir(
                lib_app.backup_path.join("contents"),
                lib_app.contents_path.clone(),
            )
            .await;
        }

        if lib_app.app.exe_path.is_some() {
            transaction.add_task(Task::RemoveDesktopShortcut);
            transaction.add_task(Task::RemoveStartMenuShortcut);
            transaction.add_task(Task::RemoveRegistry);
        }

        if let Some(path) = &lib_app.app.config.path_entries {
            transaction.add_task(Task::RemoveFromPath {
                paths: path.clone(),
            });
        }

        if !lib_app.backup_path.join("contents").exists() && lib_app.install_path.exists() {
            transaction.add_task(Task::RemoveInstallPath);
        }

        transaction.add_task(Task::CleanupBackup);

        let _ = transaction.execute().await;
        transaction.commit();
    }
}
