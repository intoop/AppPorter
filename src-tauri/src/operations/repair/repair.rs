use crate::{
    configs::{Library, Package},
    utils::*,
};
use anyhow::{Result, anyhow};
use mslnk::ShellLink;
use tokio::fs;

pub async fn repair(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    match package.package.clone() {
        Package::App(app) => {
            let install_path = &package.library_path.join(&app.id);
            let contents_path = &install_path.join("Contents");

            let mut shell_link =
                ShellLink::new(contents_path.join(contents_path.join(&app.exe_path)))?;

            if app.config.custom_icon {
                fs::remove_file(install_path.join("icon.ico")).await?;
                shell_link.set_icon_location(Some(
                    convert_base64_to_ico(&app.info.icon, install_path).await?,
                ));
            }

            if app.config.desktop_shortcut {
                remove_desktop_shortcut(&app.info.name).await?;
                create_desktop_shortcut(&shell_link, &app.info.name)?;
            }

            if app.config.start_menu_shortcut {
                remove_start_menu_shortcut(app.current_user_only, &app.info.name).await?;
                create_start_menu_shortcut(&shell_link, app.current_user_only, &app.info.name)
                    .await?;
            }

            if app.config.registry_key {
                remove_registry_entries(&app.info.name, app.current_user_only)?;
                create_registry_entries(&app, contents_path)?;
            }

            if let Some(path) = &app.config.path_entries {
                remove_from_path(path, app.current_user_only)?;
                add_to_path(path, app.current_user_only)?;
            }
        }
        Package::Tool(tool) => {
            if let Some(path) = &tool.config.path_entries {
                remove_from_path(path, true)?;
                add_to_path(path, true)?;
            }
        }
    }

    Ok(())
}
