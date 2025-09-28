use super::utils::*;
use crate::{core::utils::extract_archive_files, prelude::*};
use futures_util::future::BoxFuture;
use mslnk::ShellLink;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) enum InstallSource {
    Folder,
    Archive,
}

impl Default for InstallSource {
    fn default() -> Self {
        Self::Folder
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
pub(crate) struct InstallConfig {
    #[serde(flatten)]
    pub(crate) lib_app: LibraryApp,

    pub(crate) source: InstallSource,
    pub(crate) exe_path: Option<PathBuf>,
    pub(crate) path_entries: Vec<PathBuf>,
    pub(crate) path: String,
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
    config.lib_app.refresh().await?;
    app_handle.emit("app_install_progress", 0)?;

    fs::create_dir_all(&config.lib_app.contents_path).await?;

    match config.source {
        InstallSource::Archive => {
            extract_archive_files(
                &config.path,
                &config.lib_app.contents_path,
                Some(&app_handle),
                config.lib_app.app.archive_password.as_deref(),
                "install_progress",
            )
            .await?;
        }
        InstallSource::Folder => {
            let source_path = PathBuf::from(&config.path);
            let mut entries = fs::read_dir(&source_path).await?;

            while let Some(entry) = entries.next_entry().await? {
                let source = entry.path();
                let target = config.lib_app.contents_path.join(entry.file_name());

                if source.is_dir() {
                    copy_dir_recursive(source.to_path_buf(), target.to_path_buf()).await?;
                } else {
                    fs::copy(&source, &target).await?;
                }
            }

            app_handle.emit("install_progress", 100)?;
        }
    }

    if config.exe_path.is_some() {
        match config.source {
            InstallSource::Archive => {
                config.lib_app.app.exe_path =
                    flatten_nested_folders(&config.lib_app.contents_path, config.exe_path.clone())
                        .await?;
            }
            InstallSource::Folder => {
                if let Some(exe_path) = &config.exe_path {
                    let exe_name = exe_path
                        .file_name()
                        .ok_or(err!("Failed to get executable file name"))?
                        .to_string_lossy()
                        .to_string();

                    let actual_exe_path =
                        find_executable_in_directory(&config.lib_app.contents_path, &exe_name)
                            .await?
                            .ok_or(err!("Executable file not found"))?;

                    let relative_path = actual_exe_path
                        .strip_prefix(&config.lib_app.contents_path)
                        .map(|p| p.to_path_buf())
                        .map_err(|_| err!("Failed to compute relative path"))?;

                    config.lib_app.app.exe_path = Some(relative_path);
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
    } else {
        flatten_nested_folders(&config.lib_app.contents_path, None).await?;
    }

    if let Some(entries) = config.lib_app.app.config.path_entries {
        let new_entries = if !config.path_entries.is_empty() {
            config
                .path_entries
                .iter()
                .map(|p| config.lib_app.contents_path.join(p))
                .collect()
        } else if entries.is_empty() {
            vec![config.lib_app.contents_path.clone()]
        } else {
            entries
        };

        config.lib_app.app.config.path_entries = Some(new_entries.clone());
        add_to_path(&new_entries, &config.lib_app.app.install_scope)?;
    }

    config.lib_app.refresh().await?;
    Library::add(config.lib_app.clone()).await?;
    app_handle.emit("install_progress", 101)?;

    Ok(config.lib_app)
}

fn copy_dir_recursive(src: PathBuf, dst: PathBuf) -> BoxFuture<'static, Result<()>> {
    Box::pin(async move {
        fs::create_dir_all(&dst).await?;
        let mut entries = fs::read_dir(&src).await?;

        while let Some(entry) = entries.next_entry().await? {
            let source_path = entry.path();
            let target_path = dst.join(entry.file_name());

            if source_path.is_dir() {
                copy_dir_recursive(source_path, target_path).await?;
            } else {
                fs::copy(&source_path, &target_path).await?;
            }
        }

        Ok(())
    })
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<InstallConfig> {
    InstallConfig::new().await
}
