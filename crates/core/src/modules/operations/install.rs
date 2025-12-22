use app_porter_utils::{archive, atomic_fs, folder, icon, validation::InstallSource};

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
pub struct InstallConfig {
    #[serde(flatten)]
    pub lib_app: LibraryApp,
    pub source: InstallSource,
}

impl InstallConfig {
    pub async fn new() -> Result<InstallConfig> {
        Ok(InstallConfig {
            lib_app: LibraryApp::new()
                .await
                .context("Failed to initialize library app")?,
            ..Default::default()
        })
    }
}

pub async fn install(config: InstallConfig, tx: &OptionalSender<u32>) -> Result<LibraryApp> {
    let mut transaction = Transaction::new(config.lib_app.clone())
        .await
        .context("Failed to start install transaction")?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Installing,
    )));

    match install_setup(&mut transaction, &config.source, tx)
        .await
        .context("Failed to prepare install steps")
    {
        Ok(()) => {
            transaction.add_task(Task::UpdateOperationStatus(None));
            transaction.add_task(Task::UpdateManifest);
            transaction.add_task(Task::CleanupTemp);
            transaction.add_task(Task::CleanupBackup);

            match transaction
                .execute()
                .await
                .context("Failed to execute install transaction")
            {
                Ok(()) => {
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
    tx: &OptionalSender<u32>,
) -> Result<()> {
    tx.send(1).await?;

    let lib_app = transaction.lib_app_mut();

    folder::clean(&lib_app.temp_path).await.with_context(|| {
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
            tokio::fs::copy(path, &target_path).await.with_context(|| {
                format!(
                    "Failed to copy executable {} to {}",
                    path.display(),
                    target_path.display()
                )
            })?;
        }
        InstallSource::Archive(source_config) => {
            archive::extract(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                tx,
                lib_app.app.archive_password.as_deref(),
            )
            .await
            .with_context(|| {
                format!("Failed to extract archive {}", source_config.path.display())
            })?;
        }
        InstallSource::Folder(source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = tokio::fs::read_dir(&source_path).await.with_context(|| {
                format!("Failed to read folder source {}", source_path.display())
            })?;

            while let Some(entry) = entries.next_entry().await.with_context(|| {
                format!("Failed to read entry in folder {}", source_path.display())
            })? {
                let source_entry = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source_entry.is_dir() {
                    atomic_fs::async_copy_dir(&source_entry, &target)
                        .await
                        .with_context(|| {
                            format!(
                                "Failed to copy directory {} to {}",
                                source_entry.display(),
                                target.display()
                            )
                        })?;
                } else {
                    tokio::fs::copy(&source_entry, &target)
                        .await
                        .with_context(|| {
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

    tx.send(99).await?;

    {
        let lib_app = transaction.lib_app_mut();

        match source {
            InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
                if let Some(exe_path) = &source_config.exe_path {
                    lib_app.app.exe_path =
                        folder::flatten(&lib_app.temp_path, Some(exe_path.clone()))
                            .await
                            .with_context(|| {
                                format!(
                                    "Failed to flatten folders with entry {} under {}",
                                    exe_path.display(),
                                    lib_app.temp_path.display()
                                )
                            })?;
                } else {
                    folder::flatten(&lib_app.temp_path, None)
                        .await
                        .with_context(|| {
                            format!(
                                "Failed to flatten folders under {}",
                                lib_app.temp_path.display()
                            )
                        })?;
                }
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

    tx.send(100).await?;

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
            let _icon_path = icon::from_base64(icon, &install_path_clone)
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

    tx.send(101).await?;

    Ok(())
}
