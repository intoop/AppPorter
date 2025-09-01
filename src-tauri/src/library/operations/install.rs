use crate::operations::extract_archive_files;
use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
pub struct InstallConfig {
    #[serde(flatten)]
    pub lib_app: LibraryApp,

    pub archive_exe_path: Option<PathBuf>,
    pub archive_path_entries: Vec<PathBuf>,
    pub archive_path: String,
}

impl InstallConfig {
    pub async fn new() -> Result<InstallConfig> {
        let mut app = App::default();
        app.refresh().await?;
        let install_config = InstallConfig {
            lib_app: LibraryApp {
                app,
                ..Default::default()
            },
            ..Default::default()
        };
        Ok(install_config)
    }
}

pub async fn install(config: InstallConfig, app_handle: &AppHandle) -> Result<()> {
    let mut config = config;
    config.lib_app.app.refresh().await?;
    app_handle.emit("app_install_progress", 0)?;

    let mut app = config.lib_app.app.clone();

    fs::create_dir_all(&config.lib_app.contents_path).await?;
    extract_archive_files(
        &config.archive_path,
        &config.lib_app.contents_path,
        Some(app_handle),
        app.archive_password.as_deref(),
        "install_progress",
    )
    .await?;

    if config.archive_exe_path.is_some() {
        app.exe_path =
            super::flatten_nested_folders(&config.lib_app.contents_path, config.archive_exe_path)
                .await?;

        if let Some(exe_path) = &app.exe_path {
            let mut shell_link = ShellLink::new(config.lib_app.contents_path.join(exe_path))?;
            if app.config.custom_icon {
                if let Some(icon) = &app.info.icon {
                    let icon_path =
                        convert_base64_to_ico(icon, &config.lib_app.install_path).await?;
                    shell_link.set_icon_location(Some(icon_path));
                }
            }

            if app.config.desktop_shortcut {
                create_desktop_shortcut(&shell_link, &app.info.name)?;
            }

            if app.config.start_menu_shortcut {
                create_start_menu_shortcut(&shell_link, &app.install_scope, &app.info.name).await?;
            }

            if app.config.registry_key {
                create_registry_entries(&app, &config.lib_app.contents_path)?;
            }
        }
    } else {
        super::flatten_nested_folders(&config.lib_app.contents_path, config.archive_exe_path)
            .await?;
    }

    if let Some(entries) = app.config.path_entries {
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

        app.config.path_entries = Some(new_entries.clone());
        add_to_path(&new_entries, &app.install_scope)?;
    }

    config.lib_app.app = app;

    Library::add(config.lib_app).await?;
    app_handle.emit("install_progress", 101)?;

    Ok(())
}
