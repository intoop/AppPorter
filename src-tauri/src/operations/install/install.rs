use crate::configs::library::*;
use crate::configs::updates::{add_package, init_package};
use crate::operations::extract_archive_files;
use crate::operations::install::flatten_nested_folders;
use crate::utils::convert_base64_to_ico;
use crate::utils::path::add_to_path;
use crate::utils::registry::create_registry_entries;
use crate::utils::shortcuts::{create_desktop_shortcut, create_start_menu_shortcut};
use anyhow::{Result, anyhow};
use mslnk::ShellLink;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};
use ts_rs::TS;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
pub struct InstallConfig {
    pub package: LibraryPackage,
    pub archive_exe_path: PathBuf,
    pub archive_path_entries: Vec<PathBuf>,
    pub zip_path: String,
    pub custom_icon: bool,
}

pub async fn install_package(config: InstallConfig, app_handle: &AppHandle) -> Result<()> {
    let mut config = config;
    init_package(&mut config.package).await?;
    app_handle.emit("app_install_progress", 0)?;

    match config.package.package.clone() {
        Package::App(mut app) => {
            let install_path = &config.package.library_path.join(&app.id);
            let contents_path = &install_path.join("Contents");

            tokio::fs::create_dir_all(&contents_path).await?;
            extract_archive_files(
                &config.zip_path,
                &contents_path,
                Some(app_handle),
                app.archive_password.as_deref(),
                "install_progress",
            )
            .await?;

            app.exe_path = flatten_nested_folders(contents_path, Some(&config.archive_exe_path))
                .await?
                .ok_or(anyhow!("Failed to flatten nested folders"))?;

            let mut shell_link =
                ShellLink::new(contents_path.join(contents_path.join(&app.exe_path)))?;
            if config.custom_icon {
                let icon_path = convert_base64_to_ico(&app.info.icon, install_path).await?;
                shell_link.set_icon_location(Some(icon_path));
            }

            if app.config.desktop_shortcut {
                create_desktop_shortcut(&shell_link, &app.info.name)?;
            }

            if app.config.start_menu_shortcut {
                create_start_menu_shortcut(&shell_link, app.current_user_only, &app.info.name)
                    .await?;
            }

            if app.config.registry_key {
                create_registry_entries(&app)?;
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
                add_to_path(&new_entries, app.current_user_only)?;
            }
        }
        Package::Tool(mut tool) => {
            let install_path = &config.package.library_path.join(&tool.id);
            let contents_path = &install_path.join("Contents");

            tokio::fs::create_dir_all(&contents_path).await?;
            extract_archive_files(
                &config.zip_path,
                &contents_path,
                Some(app_handle),
                tool.archive_password.as_deref(),
                "install_progress",
            )
            .await?;

            flatten_nested_folders(contents_path, Some(&config.archive_exe_path))
                .await?
                .ok_or(anyhow!("Failed to flatten nested folders"))?;

            if let Some(entries) = tool.config.path_entries {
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

                tool.config.path_entries = Some(new_entries.clone());
                add_to_path(&new_entries, true)?;
            }
        }
    }

    add_package(config.package).await?;
    app_handle.emit("install_progress", 101)?;

    Ok(())
}
