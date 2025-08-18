use super::{AppValidationStatus, Library, ToolValidationStatus};
use crate::{library::InstallScope, prelude::*};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

impl Library {
    pub async fn validate_installs(&mut self) -> Result<()> {
        for package in &mut **self {
            match package.package.clone() {
                Package::App(mut app) => {
                    let install_path = &package.library_path.join(&app.id);
                    let contents_path = &install_path.join("Contents");

                    let files_exist = fs::try_exists(&contents_path.join(&app.exe_path))
                        .await
                        .unwrap_or(false)
                        && if let Some(entries) = &app.config.path_entries {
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

                    let registry_exist = if app.config.registry_key {
                        let key = match app.install_scope {
                            InstallScope::CurrentUser => {
                                windows_registry::CURRENT_USER.open(format!(
                                    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}",
                                    app.info.name
                                ))
                            }
                            InstallScope::AllUsers => {
                                windows_registry::LOCAL_MACHINE.open(format!(
                                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{}",
                                    app.info.name
                                ))
                            }
                        };

                        key.and_then(|key| key.get_string("Comments"))
                            .is_ok_and(|v| v == "Installed with PackPorter")
                    } else {
                        true
                    };

                    let path_entries_exist = if let Some(entries) = &app.config.path_entries {
                        let (key, path_key) = match app.install_scope {
                            InstallScope::CurrentUser => {
                                (CURRENT_USER.create("Environment")?, "Path")
                            }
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

                    app.validation_status = AppValidationStatus {
                        files_exist,
                        registry_exist,
                        path_entries_exist,
                    };

                    fs::write(
                        package.library_path.join(&app.id).join("manifest.json"),
                        serde_json::to_string_pretty(&app)?,
                    )
                    .await?;
                }
                Package::Tool(mut tool) => {
                    let files_exist = if let Some(entries) = &tool.config.path_entries {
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

                    let path_entries_exist = if let Some(entries) = &tool.config.path_entries {
                        let (key, path_key) = match tool.install_scope {
                            InstallScope::CurrentUser => {
                                (CURRENT_USER.create("Environment")?, "Path")
                            }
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

                    tool.validation_status = ToolValidationStatus {
                        files_exist,
                        path_entries_exist,
                    };

                    fs::write(
                        package.library_path.join(&tool.id).join("manifest.json"),
                        serde_json::to_string_pretty(&tool)?,
                    )
                    .await?;
                }
            }
        }
        Ok(())
    }
}
