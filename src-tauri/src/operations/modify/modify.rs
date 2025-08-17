use crate::configs::library::*;
use crate::configs::updates::add_package;
use crate::utils::convert_base64_to_ico;
use crate::utils::path::{add_to_path, remove_from_path};
use crate::utils::registry::{create_registry_entries, remove_registry_entries};
use crate::utils::shortcuts::{
    create_desktop_shortcut, create_start_menu_shortcut, remove_desktop_shortcut,
    remove_start_menu_shortcut,
};
use anyhow::{Result, anyhow};
use mslnk::ShellLink;
use tokio::fs;

pub async fn modify(new_package: LibraryPackage, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    match (old_package.package.clone(), new_package.package.clone()) {
        (Package::App(old_app), Package::App(new_app)) => {
            let install_path = &new_package.library_path.join(&new_app.id);
            let contents_path = &install_path.join("Contents");

            if old_package.library_path != new_package.library_path {
                fs::create_dir_all(&new_package.library_path).await?;
                fs_extra::dir::move_dir(
                    &old_package.library_path.join(&old_app.id),
                    &new_package.library_path,
                    &fs_extra::dir::CopyOptions::new(),
                )?;
            }

            if old_app.info.icon != new_app.info.icon
                || old_app.config.custom_icon != new_app.config.custom_icon
                || old_app.config.desktop_shortcut != new_app.config.desktop_shortcut
                || old_app.config.start_menu_shortcut != new_app.config.start_menu_shortcut
                || old_app.current_user_only != new_app.current_user_only
            {
                let mut shell_link =
                    ShellLink::new(contents_path.join(contents_path.join(&new_app.exe_path)))?;

                if old_app.info.icon != new_app.info.icon
                    || old_app.config.custom_icon != new_app.config.custom_icon
                {
                    if old_app.config.custom_icon {
                        fs::remove_file(install_path.join("icon.ico")).await?;
                    }
                    if new_app.config.custom_icon {
                        shell_link.set_icon_location(Some(
                            convert_base64_to_ico(&new_app.info.icon, install_path).await?,
                        ));
                    }
                }

                if old_app.config.desktop_shortcut != new_app.config.desktop_shortcut
                    || old_app.config.custom_icon != new_app.config.custom_icon
                    || old_app.info.icon != new_app.info.icon
                {
                    if old_app.config.desktop_shortcut {
                        remove_desktop_shortcut(&old_app.info.name).await?;
                    }
                    if new_app.config.desktop_shortcut {
                        create_desktop_shortcut(&shell_link, &new_app.info.name)?;
                    }
                }

                if old_app.config.start_menu_shortcut != new_app.config.start_menu_shortcut
                    || old_app.current_user_only != new_app.current_user_only
                    || old_app.info.icon != new_app.info.icon
                    || old_app.config.custom_icon != new_app.config.custom_icon
                {
                    if old_app.config.start_menu_shortcut {
                        remove_start_menu_shortcut(old_app.current_user_only, &old_app.info.name)
                            .await?;
                    }
                    if new_app.config.start_menu_shortcut {
                        create_start_menu_shortcut(
                            &shell_link,
                            new_app.current_user_only,
                            &new_app.info.name,
                        )
                        .await?;
                    }
                }
            }

            if old_app.config.registry_key != new_app.config.registry_key
                || old_app.info.icon != new_app.info.icon
                || old_app.config.custom_icon != new_app.config.custom_icon
            {
                if old_app.config.registry_key {
                    remove_registry_entries(&old_app.info.name, old_app.current_user_only)?;
                }
                if new_app.config.registry_key {
                    create_registry_entries(&new_app, contents_path)?;
                }
            }

            if old_app.config.path_entries != new_app.config.path_entries {
                if let Some(old_path) = &old_app.config.path_entries {
                    remove_from_path(old_path, old_app.current_user_only)?;
                }
                if let Some(new_path) = &new_app.config.path_entries {
                    add_to_path(new_path, new_app.current_user_only)?;
                }
            }
        }
        (Package::Tool(new_tool), Package::Tool(old_tool)) => {
            if old_package.library_path != new_package.library_path {
                fs::create_dir_all(&new_package.library_path).await?;
                fs_extra::dir::move_dir(
                    &old_package.library_path.join(&old_tool.id),
                    &new_package.library_path,
                    &fs_extra::dir::CopyOptions::new(),
                )?;
            }

            if old_tool.config.path_entries != new_tool.config.path_entries {
                if let Some(old_path) = &old_tool.config.path_entries {
                    remove_from_path(old_path, true)?;
                }
                if let Some(new_path) = &new_tool.config.path_entries {
                    add_to_path(new_path, true)?;
                }
            }
        }
        _ => {
            return Err(anyhow!("Cannot modify package type"));
        }
    }

    add_package(new_package).await?;

    Ok(())
}
