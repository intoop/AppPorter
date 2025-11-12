use mslnk::ShellLink;

use super::utils::*;
use crate::{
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
            lib_app: LibraryApp::new().await?,
            ..Default::default()
        })
    }
}

#[command(async)]
#[specta]
pub(crate) async fn install(config: InstallConfig, app_handle: AppHandle) -> Result<LibraryApp> {
    let mut config = config;

    config.lib_app.app.operation_status = Some(OperationStatus::Installing);
    config.lib_app.update_manifest().await?;

    match install_process(&mut config, app_handle).await {
        Ok(lib_app) => Ok(lib_app),
        Err(err) => {
            if config.lib_app.backup_path.join("contents").exists() {
                if config.lib_app.contents_path.exists() {
                    let _ = fs::remove_dir_all(&config.lib_app.contents_path).await;
                }
                let _ = fs::rename(
                    &config.lib_app.backup_path.join("contents"),
                    &config.lib_app.contents_path,
                )
                .await;
            }

            if config.lib_app.app.exe_path.is_some() {
                let _ = remove_desktop_shortcut(&config.lib_app.app.info.name).await;
                let _ = remove_start_menu_shortcut(
                    &config.lib_app.app.install_scope,
                    &config.lib_app.app.id,
                )
                .await;
                let _ = remove_registry_entries(
                    &config.lib_app.app.id,
                    &config.lib_app.app.install_scope,
                );
            }

            if let Some(path) = &config.lib_app.app.config.path_entries {
                let _ = remove_from_path(path, &config.lib_app.app.install_scope);
            }

            if !config.lib_app.backup_path.join("contents").exists()
                && config.lib_app.install_path.exists()
            {
                let _ = fs::remove_dir_all(&config.lib_app.install_path).await;
            }

            let _ = cleanup_dir(&config.lib_app.temp_path).await;
            let _ = cleanup_dir(&config.lib_app.backup_path).await;

            Err(err)
        }
    }
}

async fn install_process(config: &mut InstallConfig, app_handle: AppHandle) -> Result<LibraryApp> {
    app_handle.emit("install_progress", 1)?;

    if config.lib_app.install_path.exists() {
        fs::remove_dir_all(&config.lib_app.install_path).await?;
    }

    ensure_clean_dir(&config.lib_app.temp_path).await?;
    ensure_clean_dir(&config.lib_app.backup_path).await?;

    match config.source {
        InstallSource::Executable(ref path) => {
            let file_name = path
                .file_name()
                .ok_or_else(|| anyhow::anyhow!("Invalid executable path"))?;
            let target_path = config.lib_app.temp_path.join(file_name);
            fs::copy(path, &target_path).await?;
        }
        InstallSource::Archive(ref source_config) => {
            extract_archive_files(
                source_config.path.to_string_lossy().as_ref(),
                &config.lib_app.temp_path,
                Some(&app_handle),
                config.lib_app.app.archive_password.as_deref(),
                "install_progress",
            )
            .await?;
        }
        InstallSource::Folder(ref source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = fs::read_dir(&source_path).await?;

            while let Some(entry) = entries.next_entry().await? {
                let source = entry.path();
                let target = config.lib_app.temp_path.join(entry.file_name());

                if source.is_dir() {
                    copy_dir_recursive(source.to_path_buf(), target.to_path_buf()).await?;
                } else {
                    fs::copy(&source, &target).await?;
                }
            }
        }
    }

    app_handle.emit("install_progress", 99)?;

    if config.lib_app.contents_path.exists() {
        fs::remove_dir_all(&config.lib_app.contents_path).await?;
    }

    fs::rename(&config.lib_app.temp_path, &config.lib_app.contents_path).await?;

    copy_dir_recursive(
        config.lib_app.contents_path.clone(),
        config.lib_app.backup_path.join("contents"),
    )
    .await?;

    app_handle.emit("install_progress", 100)?;

    match &config.source {
        InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
            if let Some(exe_path) = &source_config.exe_path {
                config.lib_app.app.exe_path =
                    flatten_nested_folders(&config.lib_app.contents_path, Some(exe_path.clone()))
                        .await?;
            } else {
                flatten_nested_folders(&config.lib_app.contents_path, None).await?;
            };
        }
        InstallSource::Executable(path) => {
            if let Some(file_name) = path.file_name() {
                config.lib_app.app.exe_path = Some(PathBuf::from(file_name));
            }
        }
    }

    if let Some(exe_path) = &config.lib_app.app.exe_path {
        let mut shell_link = ShellLink::new(config.lib_app.contents_path.join(exe_path))?;

        if config.lib_app.app.config.custom_icon
            && let Some(icon) = &config.lib_app.app.info.icon
        {
            let icon_path = convert_base64_to_ico(icon, &config.lib_app.install_path).await?;
            shell_link.set_icon_location(Some(icon_path));
        }

        if config.lib_app.app.config.desktop_shortcut {
            create_desktop_shortcut(&shell_link, &config.lib_app.app.info.name)?;
        }

        if config.lib_app.app.config.start_menu_shortcut {
            create_start_menu_shortcut(
                &shell_link,
                &config.lib_app.app.install_scope,
                &config.lib_app.app.id,
                &config.lib_app.app.info.name,
            )
            .await?;
        }

        if config.lib_app.app.config.registry_key {
            create_registry_entries(&config.lib_app.app, &config.lib_app.contents_path)?;
        }
    }

    match &config.source {
        InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
            if let Some(entries) = &config.lib_app.app.config.path_entries {
                let new_entries = if !source_config.path_entries.is_empty() {
                    source_config
                        .path_entries
                        .iter()
                        .map(|p| config.lib_app.contents_path.join(p))
                        .collect()
                } else if entries.is_empty() {
                    vec![config.lib_app.contents_path.clone()]
                } else {
                    entries.clone()
                };

                config.lib_app.app.config.path_entries = Some(new_entries.clone());
                add_to_path(&new_entries, &config.lib_app.app.install_scope)?;
            }
        }
        InstallSource::Executable(_) => {
            if let Some(entries) = &config.lib_app.app.config.path_entries
                && !entries.is_empty()
            {
                let new_entries = vec![config.lib_app.contents_path.clone()];
                config.lib_app.app.config.path_entries = Some(new_entries.clone());
                add_to_path(&new_entries, &config.lib_app.app.install_scope)?;
            }
        }
    }

    config.lib_app.app.operation_status = None;
    config.lib_app.update_manifest().await?;

    cleanup_dir(&config.lib_app.temp_path).await?;
    cleanup_dir(&config.lib_app.backup_path).await?;

    app_handle.emit("install_progress", 101)?;

    Ok(config.lib_app.clone())
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<InstallConfig> {
    let config = InstallConfig::new().await?;
    Ok(config)
}
