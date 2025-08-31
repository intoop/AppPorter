use super::{AppValidationStatus, Library};
use crate::{library::InstallScope, prelude::*};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

impl Library {
    pub async fn validate_installs(&mut self) -> Result<()> {
        for app in &mut **self {
            let mut app_data = app.app.clone();
            let install_path = &app.library_path.join(&app_data.id);
            let contents_path = &install_path.join("Contents");

            let files_exist = if let Some(exe_path) = &app_data.exe_path {
                fs::try_exists(&contents_path.join(exe_path))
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
                        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}",
                        app_data.info.name
                    )),
                    InstallScope::AllUsers => windows_registry::LOCAL_MACHINE.open(format!(
                        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{}",
                        app_data.info.name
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
                app.library_path.join(&app_data.id).join("manifest.json"),
                serde_json::to_string_pretty(&app_data)?,
            )
            .await?;

            app.app = app_data;
        }
        Ok(())
    }
}
