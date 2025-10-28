use super::utils::*;
use crate::{core::library::OperationStatus, prelude::*};
use mslnk::ShellLink;

#[command(async)]
#[specta]
pub(crate) async fn repair_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    repair(lib_app.clone()).await
}

pub(crate) async fn repair(lib_app: LibraryApp) -> Result<()> {
    repair_process(lib_app.clone()).await
}

async fn repair_process(mut lib_app: LibraryApp) -> Result<()> {
    lib_app.app.operation_status = Some(OperationStatus::Repairing);
    lib_app.update_manifest().await?;

    if let Some(exe_path) = &lib_app.app.exe_path {
        let mut shell_link = ShellLink::new(lib_app.contents_path.join(exe_path))?;

        if lib_app.app.config.custom_icon {
            fs::remove_file(lib_app.install_path.join("icon.ico")).await?;
            if let Some(icon) = &lib_app.app.info.icon {
                shell_link.set_icon_location(Some(
                    convert_base64_to_ico(icon, &lib_app.install_path).await?,
                ));
            }
        }

        if lib_app.app.config.desktop_shortcut {
            remove_desktop_shortcut(&lib_app.app.info.name).await?;
            create_desktop_shortcut(&shell_link, &lib_app.app.info.name)?;
        }

        if lib_app.app.config.start_menu_shortcut {
            remove_start_menu_shortcut(&lib_app.app.install_scope, &lib_app.app.id).await?;
            create_start_menu_shortcut(
                &shell_link,
                &lib_app.app.install_scope,
                &lib_app.app.id,
                &lib_app.app.info.name,
            )
            .await?;
        }

        if lib_app.app.config.registry_key {
            remove_registry_entries(&lib_app.app.id, &lib_app.app.install_scope)?;
            create_registry_entries(&lib_app.app, &lib_app.contents_path)?;
        }
    }

    if let Some(path) = &lib_app.app.config.path_entries {
        remove_from_path(path, &lib_app.app.install_scope)?;
        add_to_path(path, &lib_app.app.install_scope)?;
    }

    lib_app.app.operation_status = None;
    lib_app.update_manifest().await?;

    Ok(())
}
