use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;

pub async fn modify(new_package: LibraryPackage, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    let old_pkg = &old_package.package;
    let new_pkg = &new_package.package;
    let install_path = &new_package.library_path.join(&new_pkg.id);
    let contents_path = &install_path.join("Contents");

    if old_package.library_path != new_package.library_path {
        fs::create_dir_all(&new_package.library_path).await?;
        fs_extra::dir::move_dir(
            old_package.library_path.join(&old_pkg.id),
            &new_package.library_path,
            &fs_extra::dir::CopyOptions::new(),
        )?;
    }

    if new_pkg.exe_path.is_some() {
        if old_pkg.info.icon != new_pkg.info.icon
            || old_pkg.config.custom_icon != new_pkg.config.custom_icon
            || old_pkg.config.desktop_shortcut != new_pkg.config.desktop_shortcut
            || old_pkg.config.start_menu_shortcut != new_pkg.config.start_menu_shortcut
            || old_pkg.install_scope != new_pkg.install_scope
        {
            if let Some(exe_path) = &new_pkg.exe_path {
                let mut shell_link = ShellLink::new(contents_path.join(exe_path))?;

                if old_pkg.info.icon != new_pkg.info.icon
                    || old_pkg.config.custom_icon != new_pkg.config.custom_icon
                {
                    if old_pkg.config.custom_icon {
                        fs::remove_file(install_path.join("icon.ico")).await?;
                    }
                    if new_pkg.config.custom_icon {
                        if let Some(icon) = &new_pkg.info.icon {
                            shell_link.set_icon_location(Some(
                                convert_base64_to_ico(icon, install_path).await?,
                            ));
                        }
                    }
                }

                if old_pkg.config.desktop_shortcut != new_pkg.config.desktop_shortcut
                    || old_pkg.config.custom_icon != new_pkg.config.custom_icon
                    || old_pkg.info.icon != new_pkg.info.icon
                {
                    if old_pkg.config.desktop_shortcut {
                        remove_desktop_shortcut(&old_pkg.info.name).await?;
                    }
                    if new_pkg.config.desktop_shortcut {
                        create_desktop_shortcut(&shell_link, &new_pkg.info.name)?;
                    }
                }

                if old_pkg.config.start_menu_shortcut != new_pkg.config.start_menu_shortcut
                    || old_pkg.install_scope != new_pkg.install_scope
                    || old_pkg.info.icon != new_pkg.info.icon
                    || old_pkg.config.custom_icon != new_pkg.config.custom_icon
                {
                    if old_pkg.config.start_menu_shortcut {
                        remove_start_menu_shortcut(&old_pkg.install_scope, &old_pkg.info.name)
                            .await?;
                    }
                    if new_pkg.config.start_menu_shortcut {
                        create_start_menu_shortcut(
                            &shell_link,
                            &new_pkg.install_scope,
                            &new_pkg.info.name,
                        )
                        .await?;
                    }
                }
            }
        }

        if old_pkg.config.registry_key != new_pkg.config.registry_key
            || old_pkg.info.icon != new_pkg.info.icon
            || old_pkg.config.custom_icon != new_pkg.config.custom_icon
        {
            if old_pkg.config.registry_key {
                remove_registry_entries(&old_pkg.info.name, &old_pkg.install_scope)?;
            }
            if new_pkg.config.registry_key {
                create_registry_entries(&new_pkg, contents_path)?;
            }
        }
    }

    if old_pkg.config.path_entries != new_pkg.config.path_entries {
        if let Some(old_path) = &old_pkg.config.path_entries {
            remove_from_path(old_path, &old_pkg.install_scope)?;
        }
        if let Some(new_path) = &new_pkg.config.path_entries {
            add_to_path(new_path, &new_pkg.install_scope)?;
        }
    }

    Library::add(new_package).await?;

    Ok(())
}
