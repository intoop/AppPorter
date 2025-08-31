use crate::prelude::*;
use crate::utils::*;

pub async fn uninstall(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let app = library
        .get_app(id)
        .await
        .ok_or(anyhow!("App with ID {} not found", id))?;

    let pkg = &app.app;
    let install_path = &app.library_path.join(&pkg.id);

    if pkg.exe_path.is_some() {
        if pkg.config.desktop_shortcut {
            remove_desktop_shortcut(&pkg.info.name).await?;
        }

        if pkg.config.start_menu_shortcut {
            remove_start_menu_shortcut(&pkg.install_scope, &pkg.info.name).await?;
        }

        if pkg.config.registry_key {
            remove_registry_entries(&pkg.info.name, &pkg.install_scope)?;
        }
    }

    if let Some(path) = &pkg.config.path_entries {
        remove_from_path(path, &pkg.install_scope)?;
    }

    if install_path.exists() {
        fs::remove_dir_all(install_path).await?;
    }

    Ok(())
}
