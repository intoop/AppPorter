use app_porter_shared::types::InstallScope;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::{
    library::AppValidationStatus,
    prelude::*,
    utils::{RecoveryAction, RecoveryManager},
};

impl Library {
    pub async fn validate_installs(&mut self) -> Result<()> {
        for lib_app in &mut **self {
            let mut app_data = lib_app.app.clone();

            let files_exist = if let Some(exe_path) = &app_data.exe_path {
                tokio::fs::try_exists(&lib_app.contents_path.join(exe_path))
                    .await
                    .unwrap_or(false)
            } else {
                true
            } && if let Some(entries) = &app_data.config.path_entries {
                let mut all = true;
                for entry in entries {
                    match tokio::fs::read_dir(entry).await {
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

            tokio::fs::write(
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

    pub async fn clean_failed_operations(&mut self) -> Result<()> {
        let mut errors = Vec::new();

        for lib_app in &**self {
            let recovery_manager = RecoveryManager::new(lib_app.clone());

            match recovery_manager.recover().await {
                Ok(action) => match action {
                    RecoveryAction::None => {}
                    RecoveryAction::CleanupOnly => {
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                    RecoveryAction::StatusCleared => {
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                    RecoveryAction::RolledBack => {
                        eprintln!("Successfully rolled back app {}", lib_app.app.id);
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed after rollback for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                    RecoveryAction::Restored => {
                        eprintln!("Successfully restored app {} from backup", lib_app.app.id);
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed after restore for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                    RecoveryAction::ReplayRequired => {
                        eprintln!(
                            "Warning: App {} has WAL replay required status, but should have been handled.",
                            lib_app.app.id
                        );
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                    RecoveryAction::Replayed => {
                        eprintln!("Successfully replayed WAL for app {}", lib_app.app.id);
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed after replay for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                    RecoveryAction::RollbackRequired => {
                        eprintln!(
                            "Warning: App {} requires rollback due to corrupted WAL. Attempting restore from backup.",
                            lib_app.app.id
                        );
                        if let Err(e) = recovery_manager.restore_from_backup_public().await {
                            eprintln!("Failed to restore app {}: {:?}", lib_app.app.id, e);
                            errors
                                .push(format!("Failed to restore app {}: {:?}", lib_app.app.id, e));
                        }
                        if let Err(e) = recovery_manager.cleanup_temp_and_backup().await {
                            eprintln!(
                                "Warning: Cleanup failed for app {}: {:?}",
                                lib_app.app.id, e
                            );
                        }
                    }
                },
                Err(e) => {
                    eprintln!("Recovery failed for app {}: {:?}", lib_app.app.id, e);
                    errors.push(format!(
                        "Recovery failed for app {}: {:?}",
                        lib_app.app.id, e
                    ));
                }
            }
        }

        if !errors.is_empty() {
            eprintln!("Recovery completed with {} errors", errors.len());
            for error in &errors {
                eprintln!("  - {}", error);
            }
        }

        Ok(())
    }
}
