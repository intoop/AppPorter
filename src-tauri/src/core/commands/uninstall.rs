use super::utils::*;
use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn uninstall_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    uninstall(lib_app).await
}

pub(crate) async fn uninstall(lib_app: LibraryApp) -> Result<()> {
    match uninstall_process(lib_app.clone()).await {
        Ok(_) => Ok(()),
        Err(err) => Err(err),
    }
}

async fn uninstall_process(lib_app: LibraryApp) -> Result<()> {
    if lib_app.app.exe_path.is_some() {
        if lib_app.app.config.desktop_shortcut {
            remove_desktop_shortcut(&lib_app.app.info.name).await?;
        }

        if lib_app.app.config.start_menu_shortcut {
            remove_start_menu_shortcut(&lib_app.app.install_scope, &lib_app.app.id).await?;
        }

        if lib_app.app.config.registry_key {
            remove_registry_entries(&lib_app.app.id, &lib_app.app.install_scope)?;
        }
    }

    if let Some(path) = &lib_app.app.config.path_entries {
        remove_from_path(path, &lib_app.app.install_scope)?;
    }

    if lib_app.install_path.exists() {
        fs::remove_dir_all(lib_app.install_path).await?;
    }

    Ok(())
}
