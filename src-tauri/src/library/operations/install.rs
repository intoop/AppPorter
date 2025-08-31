use crate::operations::extract_archive_files;
use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
pub struct InstallConfig {
    #[serde(flatten)]
    pub app: LibraryApp,

    pub archive_exe_path: Option<PathBuf>,
    pub archive_path_entries: Vec<PathBuf>,
    pub zip_path: String,
}

impl InstallConfig {
    pub async fn new() -> Result<InstallConfig> {
        let mut app = App::default();
        app.refresh().await?;
        let install_config = InstallConfig {
            app: LibraryApp {
                app,
                ..Default::default()
            },
            ..Default::default()
        };
        Ok(install_config)
    }
}

pub async fn install(config: InstallConfig, app_handle: &AppHandle) -> Result<()> {
    println!("{config:#?}");
    let mut config = config;
    config.app.app.refresh().await?;
    app_handle.emit("app_install_progress", 0)?;

    let mut app = config.app.app.clone();
    let install_path = &config.app.library_path.join(&app.id);
    let contents_path = &install_path.join("Contents");

    fs::create_dir_all(&contents_path).await?;
    extract_archive_files(
        &config.zip_path,
        contents_path,
        Some(app_handle),
        app.archive_password.as_deref(),
        "install_progress",
    )
    .await?;

    if config.archive_exe_path.is_some() {
        app.exe_path =
            super::flatten_nested_folders(contents_path, config.archive_exe_path).await?;

        if let Some(exe_path) = &app.exe_path {
            let mut shell_link = ShellLink::new(contents_path.join(exe_path))?;
            if app.config.custom_icon {
                if let Some(icon) = &app.info.icon {
                    let icon_path = convert_base64_to_ico(icon, install_path).await?;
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
                create_registry_entries(&app, contents_path)?;
            }
        }
    } else {
        super::flatten_nested_folders(contents_path, config.archive_exe_path).await?;
    }

    if let Some(entries) = app.config.path_entries {
        let new_entries = if !config.archive_path_entries.is_empty() {
            config
                .archive_path_entries
                .iter()
                .map(|p| contents_path.join(p))
                .collect()
        } else if entries.is_empty() {
            vec![contents_path.clone()]
        } else {
            entries
        };

        app.config.path_entries = Some(new_entries.clone());
        add_to_path(&new_entries, &app.install_scope)?;
    }

    config.app.app = app;

    Library::add(config.app).await?;
    app_handle.emit("install_progress", 101)?;

    Ok(())
}
