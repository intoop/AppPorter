use crate::{
    configs::{Library, Package},
    utils::*,
};
use anyhow::{Result, anyhow};
use tokio::fs;

pub async fn uninstall(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    match package.package.clone() {
        Package::App(app) => {
            let install_path = &package.library_path.join(&app.id);

            if app.config.desktop_shortcut {
                remove_desktop_shortcut(&app.info.name).await?;
            }

            if app.config.start_menu_shortcut {
                remove_start_menu_shortcut(app.current_user_only, &app.info.name).await?;
            }

            if app.config.registry_key {
                remove_registry_entries(&app.info.name, app.current_user_only)?;
            }

            if let Some(path) = &app.config.path_entries {
                remove_from_path(path, app.current_user_only)?;
            }

            if install_path.exists() {
                fs::remove_dir_all(install_path).await?;
            }
        }
        Package::Tool(tool) => {
            let install_path = &package.library_path.join(&tool.id);

            if let Some(path) = &tool.config.path_entries {
                remove_from_path(path, true)?;
            }

            if install_path.exists() {
                fs::remove_dir_all(install_path).await?;
            }
        }
    }

    Ok(())
}
