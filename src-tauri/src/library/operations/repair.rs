use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;

pub async fn repair(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library
        .get_app(id)
        .await
        .ok_or(anyhow!("App with ID {} not found", id))?;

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
            remove_start_menu_shortcut(
                &lib_app.app.install_scope,
                &lib_app.app.id,
                &lib_app.app.info.name,
            )
            .await?;
            create_start_menu_shortcut(
                &shell_link,
                &lib_app.app.install_scope,
                &lib_app.app.id,
                &lib_app.app.info.name,
            )
            .await?;
        }

        if lib_app.app.config.registry_key {
            remove_registry_entries(&lib_app.app.info.name, &lib_app.app.install_scope)?;
            create_registry_entries(&lib_app.app, &lib_app.contents_path)?;
        }
    }

    if let Some(path) = &lib_app.app.config.path_entries {
        remove_from_path(path, &lib_app.app.install_scope)?;
        add_to_path(path, &lib_app.app.install_scope)?;
    }

    Ok(())
}
