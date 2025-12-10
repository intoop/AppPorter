use super::super::{core::*, utils::*};
use crate::{
    Context,
    app::utils::InstallSource,
    core::{library::OperationStatus, utils::extract_archive_files},
    prelude::*,
};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
pub(crate) struct InstallConfig {
    #[serde(flatten)]
    pub(crate) lib_app: LibraryApp,
    pub(crate) source: InstallSource,
}

impl InstallConfig {
    pub(crate) async fn new() -> Result<InstallConfig> {
        Ok(InstallConfig {
            lib_app: LibraryApp::new()
                .await
                .context("Failed to initialize library app")?,
            ..Default::default()
        })
    }
}

#[command(async)]
#[specta]
pub(crate) async fn install(config: InstallConfig, app_handle: AppHandle) -> Result<LibraryApp> {
    println!("Starting install with config: {:#?}", config);
    let mut transaction = Transaction::new(config.lib_app.clone())
        .await
        .context("Failed to start install transaction")?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Installing,
    )));

    match install_setup(&mut transaction, &config.source, app_handle)
        .await
        .context("Failed to prepare install steps")
    {
        Ok(_) => {
            transaction.add_task(Task::UpdateOperationStatus(None));
            transaction.add_task(Task::UpdateManifest);
            transaction.add_task(Task::CleanupTemp);
            transaction.add_task(Task::CleanupBackup);
            
            match transaction
                .execute()
                .await
                .context("Failed to execute install transaction")
            {
                Ok(_) => {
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
    app_handle: AppHandle,
) -> Result<()> {
    app_handle
        .emit("install_progress", 1)
        .context("Failed to emit initial install progress")?;

    let lib_app = transaction.lib_app_mut();

    ensure_clean_dir(&lib_app.temp_path)
        .await
        .with_context(|| {
            format!(
                "Failed to prepare temp directory at {}",
                lib_app.temp_path.display()
            )
        })?;

    match source {
        InstallSource::Executable(path) => {
            let file_name = path
                .file_name()
                .ok_or_else(|| err!("Invalid executable path"))?;
            let target_path = lib_app.temp_path.join(file_name);
            fs::copy(path, &target_path).await.with_context(|| {
                format!(
                    "Failed to copy executable {} to {}",
                    path.display(),
                    target_path.display()
                )
            })?;
        }
        InstallSource::Archive(source_config) => {
            extract_archive_files(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                Some(&app_handle),
                lib_app.app.archive_password.as_deref(),
                "install_progress",
            )
            .await
            .with_context(|| {
                format!("Failed to extract archive {}", source_config.path.display())
            })?;
        }
        InstallSource::Folder(source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = fs::read_dir(&source_path).await.with_context(|| {
                format!("Failed to read folder source {}", source_path.display())
            })?;

            while let Some(entry) = entries.next_entry().await.with_context(|| {
                format!("Failed to read entry in folder {}", source_path.display())
            })? {
                let source_entry = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source_entry.is_dir() {
                    copy_dir_recursive(source_entry.to_path_buf(), target.to_path_buf())
                        .await
                        .with_context(|| {
                            format!(
                                "Failed to copy directory {} to {}",
                                source_entry.display(),
                                target.display()
                            )
                        })?;
                } else {
                    fs::copy(&source_entry, &target).await.with_context(|| {
                        format!(
                            "Failed to copy file {} to {}",
                            source_entry.display(),
                            target.display()
                        )
                    })?;
                }
            }
        }
    }

    app_handle
        .emit("install_progress", 99)
        .context("Failed to emit install progress 99")?;

    {
        let lib_app = transaction.lib_app_mut();

        match source {
            InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
                if let Some(exe_path) = &source_config.exe_path {
                    lib_app.app.exe_path =
                        flatten_nested_folders(&lib_app.temp_path, Some(exe_path.clone()))
                            .await
                            .with_context(|| {
                                format!(
                                    "Failed to flatten folders with entry {} under {}",
                                    exe_path.display(),
                                    lib_app.temp_path.display()
                                )
                            })?;
                } else {
                    flatten_nested_folders(&lib_app.temp_path, None)
                        .await
                        .with_context(|| {
                            format!(
                                "Failed to flatten folders under {}",
                                lib_app.temp_path.display()
                            )
                        })?;
                };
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

    app_handle
        .emit("install_progress", 100)
        .context("Failed to emit install progress 100")?;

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
            let _icon_path = convert_base64_to_ico(icon, &install_path_clone)
                .await
                .with_context(|| {
                    format!(
                        "Failed to write custom icon into {}",
                        install_path_clone.display()
                    )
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

    app_handle
        .emit("install_progress", 101)
        .context("Failed to emit final install progress")?;

    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<InstallConfig> {
    let config = InstallConfig::new()
        .await
        .context("Failed to create new install config")?;
    Ok(config)
}
