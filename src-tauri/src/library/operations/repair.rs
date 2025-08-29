use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;

pub async fn repair(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    let pkg = &package.package;
    let install_path = &package.library_path.join(&pkg.id);
    let contents_path = &install_path.join("Contents");

    if let Some(exe_path) = &pkg.exe_path {
        let mut shell_link = ShellLink::new(contents_path.join(exe_path))?;

        if pkg.config.custom_icon {
            fs::remove_file(install_path.join("icon.ico")).await?;
            if let Some(icon) = &pkg.info.icon {
                shell_link
                    .set_icon_location(Some(convert_base64_to_ico(icon, install_path).await?));
            }
        }

        if pkg.config.desktop_shortcut {
            remove_desktop_shortcut(&pkg.info.name).await?;
            create_desktop_shortcut(&shell_link, &pkg.info.name)?;
        }

        if pkg.config.start_menu_shortcut {
            remove_start_menu_shortcut(&pkg.install_scope, &pkg.info.name).await?;
            create_start_menu_shortcut(&shell_link, &pkg.install_scope, &pkg.info.name).await?;
        }

        if pkg.config.registry_key {
            remove_registry_entries(&pkg.info.name, &pkg.install_scope)?;
            create_registry_entries(&pkg, contents_path)?;
        }
    }

    if let Some(path) = &pkg.config.path_entries {
        remove_from_path(path, &pkg.install_scope)?;
        add_to_path(path, &pkg.install_scope)?;
    }

    Ok(())
}
