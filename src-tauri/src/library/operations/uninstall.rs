use crate::prelude::*;
use crate::utils::*;

pub async fn uninstall(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    match &package.package {
        Package::App(app) => {
            let install_path = &package.library_path.join(&app.id);

            if app.config.desktop_shortcut {
                remove_desktop_shortcut(&app.info.name).await?;
            }

            if app.config.start_menu_shortcut {
                remove_start_menu_shortcut(&app.install_scope, &app.info.name).await?;
            }

            if app.config.registry_key {
                remove_registry_entries(&app.info.name, &app.install_scope)?;
            }

            if let Some(path) = &app.config.path_entries {
                remove_from_path(path, &app.install_scope)?;
            }

            if install_path.exists() {
                fs::remove_dir_all(install_path).await?;
            }
        }
        Package::Tool(tool) => {
            let install_path = &package.library_path.join(&tool.id);

            if let Some(path) = &tool.config.path_entries {
                remove_from_path(path, &tool.install_scope)?;
            }

            if install_path.exists() {
                fs::remove_dir_all(install_path).await?;
            }
        }
    }

    Ok(())
}
