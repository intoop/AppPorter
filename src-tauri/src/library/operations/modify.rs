use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;

pub async fn modify(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_lib_app = library
        .get_app(id)
        .await
        .ok_or(anyhow!("App with ID {} not found", id))?;

    if old_lib_app.library_path != new_lib_app.library_path {
        fs::create_dir_all(&new_lib_app.library_path).await?;
        fs_extra::dir::move_dir(
            old_lib_app.library_path.join(&old_lib_app.app.id),
            &new_lib_app.library_path,
            &fs_extra::dir::CopyOptions::new(),
        )?;
    }

    if new_lib_app.app.exe_path.is_some() {
        if old_lib_app.app.info.icon != new_lib_app.app.info.icon
            || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
            || old_lib_app.app.config.desktop_shortcut != new_lib_app.app.config.desktop_shortcut
            || old_lib_app.app.config.start_menu_shortcut
                != new_lib_app.app.config.start_menu_shortcut
            || old_lib_app.app.install_scope != new_lib_app.app.install_scope
        {
            if let Some(exe_path) = &new_lib_app.app.exe_path {
                let mut shell_link = ShellLink::new(new_lib_app.contents_path.join(exe_path))?;

                if old_lib_app.app.info.icon != new_lib_app.app.info.icon
                    || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
                {
                    if old_lib_app.app.config.custom_icon {
                        fs::remove_file(new_lib_app.install_path.join("icon.ico")).await?;
                    }
                    if new_lib_app.app.config.custom_icon {
                        if let Some(icon) = &new_lib_app.app.info.icon {
                            shell_link.set_icon_location(Some(
                                convert_base64_to_ico(icon, &new_lib_app.install_path).await?,
                            ));
                        }
                    }
                }

                if old_lib_app.app.config.desktop_shortcut
                    != new_lib_app.app.config.desktop_shortcut
                    || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
                    || old_lib_app.app.info.icon != new_lib_app.app.info.icon
                {
                    if old_lib_app.app.config.desktop_shortcut {
                        remove_desktop_shortcut(&old_lib_app.app.info.name).await?;
                    }
                    if new_lib_app.app.config.desktop_shortcut {
                        create_desktop_shortcut(&shell_link, &new_lib_app.app.info.name)?;
                    }
                }

                if old_lib_app.app.config.start_menu_shortcut
                    != new_lib_app.app.config.start_menu_shortcut
                    || old_lib_app.app.install_scope != new_lib_app.app.install_scope
                    || old_lib_app.app.info.icon != new_lib_app.app.info.icon
                    || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
                {
                    if old_lib_app.app.config.start_menu_shortcut {
                        remove_start_menu_shortcut(
                            &old_lib_app.app.install_scope,
                            &old_lib_app.app.id,
                            &old_lib_app.app.info.name,
                        )
                        .await?;
                    }
                    if new_lib_app.app.config.start_menu_shortcut {
                        create_start_menu_shortcut(
                            &shell_link,
                            &new_lib_app.app.install_scope,
                            &new_lib_app.app.id,
                            &new_lib_app.app.info.name,
                        )
                        .await?;
                    }
                }
            }
        }

        if old_lib_app.app.config.registry_key != new_lib_app.app.config.registry_key
            || old_lib_app.app.info.icon != new_lib_app.app.info.icon
            || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
        {
            if old_lib_app.app.config.registry_key {
                remove_registry_entries(
                    &old_lib_app.app.info.name,
                    &old_lib_app.app.install_scope,
                )?;
            }
            if new_lib_app.app.config.registry_key {
                create_registry_entries(&new_lib_app.app, &new_lib_app.contents_path)?;
            }
        }
    }

    if old_lib_app.app.config.path_entries != new_lib_app.app.config.path_entries {
        if let Some(old_path) = &old_lib_app.app.config.path_entries {
            remove_from_path(old_path, &old_lib_app.app.install_scope)?;
        }
        if let Some(new_path) = &new_lib_app.app.config.path_entries {
            add_to_path(new_path, &new_lib_app.app.install_scope)?;
        }
    }

    Library::add(new_lib_app).await?;

    Ok(())
}
