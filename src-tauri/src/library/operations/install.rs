use crate::operations::extract_archive_files;
use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
pub struct InstallConfig {
    #[serde(flatten)]
    pub lib_app: LibraryApp,

    pub archive_exe_path: Option<PathBuf>,
    pub archive_path_entries: Vec<PathBuf>,
    pub archive_path: String,
}

impl InstallConfig {
    pub async fn new() -> Result<InstallConfig> {
        Ok(InstallConfig {
            lib_app: LibraryApp::new().await?,
            ..Default::default()
        })
    }

    pub async fn refresh(&mut self) -> Result<()> {
        self.lib_app.refresh().await?;
        Ok(())
    }
}

#[command(async)]
#[specta]
pub async fn install(config: InstallConfig, app_handle: AppHandle) -> Result<LibraryApp> {
    let mut config = config;
    config.lib_app.refresh().await?;
    app_handle.emit("app_install_progress", 0)?;

    fs::create_dir_all(&config.lib_app.contents_path).await?;
    extract_archive_files(
        &config.archive_path,
        &config.lib_app.contents_path,
        Some(&app_handle),
        config.lib_app.app.archive_password.as_deref(),
        "install_progress",
    )
    .await?;

    if config.archive_exe_path.is_some() {
        config.lib_app.app.exe_path =
            super::flatten_nested_folders(&config.lib_app.contents_path, config.archive_exe_path)
                .await?;

        if let Some(exe_path) = &config.lib_app.app.exe_path {
            let mut shell_link = ShellLink::new(config.lib_app.contents_path.join(exe_path))?;
            if config.lib_app.app.config.custom_icon {
                if let Some(icon) = &config.lib_app.app.info.icon {
                    let icon_path =
                        convert_base64_to_ico(icon, &config.lib_app.install_path).await?;
                    shell_link.set_icon_location(Some(icon_path));
                }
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
        super::flatten_nested_folders(&config.lib_app.contents_path, config.archive_exe_path)
            .await?;
    }

    if let Some(entries) = config.lib_app.app.config.path_entries {
        let new_entries = if !config.archive_path_entries.is_empty() {
            config
                .archive_path_entries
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

#[command(async)]
#[specta]
pub async fn new_install_config() -> Result<InstallConfig> {
    InstallConfig::new().await
}

#[command(async)]
#[specta]
pub async fn refresh_install_config(mut config: InstallConfig) -> Result<InstallConfig> {
    config.refresh().await?;
    Ok(config)
}
