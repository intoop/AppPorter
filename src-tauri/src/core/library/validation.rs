use mslnk::ShellLink;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::{
    core::{
        commands::{self, utils::*},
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
            if let Some(operation_status) = &lib_app.app.operation_status {
                match operation_status {
                    OperationStatus::Installing => {
                        let _ = commands::uninstall(lib_app.clone()).await;
                        let _ = cleanup_dir(&lib_app.temp_path).await;
                        let _ = cleanup_dir(&lib_app.backup_path).await;
                    }
                    OperationStatus::Uninstalling => {
                        if lib_app.backup_path.exists() {
                            if let Some(exe_path) = &lib_app.app.exe_path
                                && let Ok(mut shell_link) =
                                    ShellLink::new(lib_app.contents_path.join(exe_path))
                            {
                                if lib_app.app.config.custom_icon
                                    && let Some(icon) = &lib_app.app.info.icon
                                    && let Ok(icon_path) =
                                        convert_base64_to_ico(icon, &lib_app.install_path).await
                                {
                                    shell_link.set_icon_location(Some(icon_path));
                                }

                                if lib_app.app.config.desktop_shortcut {
                                    let _ = create_desktop_shortcut(
                                        &shell_link,
                                        &lib_app.app.info.name,
                                    );
                                }

                                if lib_app.app.config.start_menu_shortcut {
                                    let _ = create_start_menu_shortcut(
                                        &shell_link,
                                        &lib_app.app.install_scope,
                                        &lib_app.app.id,
                                        &lib_app.app.info.name,
                                    )
                                    .await;
                                }

                                if lib_app.app.config.registry_key {
                                    let _ = create_registry_entries(
                                        &lib_app.app,
                                        &lib_app.contents_path,
                                    );
                                }
                            }

                            if let Some(path) = &lib_app.app.config.path_entries {
                                let _ = add_to_path(path, &lib_app.app.install_scope);
                            }

                            let _ = cleanup_dir(&lib_app.backup_path).await;
                        }

                        let mut updated_lib_app = lib_app.clone();
                        updated_lib_app.app.operation_status = None;
                        let _ = updated_lib_app.update_manifest().await;
                    }
                    OperationStatus::Updating => {
                        todo!()
                    }
                    OperationStatus::Repairing => {
                        let _ = cleanup_dir(&lib_app.backup_path).await;
                        let _ = cleanup_dir(&lib_app.temp_path).await;

                        let mut updated_lib_app = lib_app.clone();
                        updated_lib_app.app.operation_status = None;
                        let _ = updated_lib_app.update_manifest().await;
                    }
                    OperationStatus::Modifying => {
                        let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
                        if backup_manifest_path.exists()
                            && let Ok(backup_content) =
                                fs::read_to_string(&backup_manifest_path).await
                            && let Ok(old_app) = serde_json::from_str::<App>(&backup_content)
                            && let Ok(mut restored_lib_app) =
                                LibraryApp::from(old_app, &lib_app.library_path).await
                        {
                            if lib_app.backup_path.join("contents").exists() {
                                if lib_app.contents_path.exists() {
                                    let _ = fs::remove_dir_all(&lib_app.contents_path).await;
                                }
                                let _ = fs::rename(
                                    &lib_app.backup_path.join("contents"),
                                    &lib_app.contents_path,
                                )
                                .await;
                            }

                            restored_lib_app.app.operation_status = None;
                            let _ = restored_lib_app.update_manifest().await;
                        }

                        let _ = cleanup_dir(&lib_app.temp_path).await;
                        let _ = cleanup_dir(&lib_app.backup_path).await;
                    }
                    OperationStatus::Reinstalling => {
                        if lib_app.backup_path.exists() && !lib_app.contents_path.exists() {
                            let _ = fs::rename(&lib_app.backup_path, &lib_app.contents_path).await;
                        }

                        let _ = cleanup_dir(&lib_app.temp_path).await;
                        let _ = cleanup_dir(&lib_app.backup_path).await;

                        let mut updated_lib_app = lib_app.clone();
                        updated_lib_app.app.operation_status = None;
                        let _ = updated_lib_app.update_manifest().await;
                    }
                }
            }

            let _ = cleanup_dir(&lib_app.temp_path).await;
            let _ = cleanup_dir(&lib_app.backup_path).await;
        }

        Ok(())
    }
}
