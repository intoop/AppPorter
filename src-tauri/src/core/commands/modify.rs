use super::utils::*;
use crate::{
    core::{commands::uninstall, library::OperationStatus},
    prelude::*,
};
use mslnk::ShellLink;

#[command(async)]
#[specta]
pub(crate) async fn modify_id(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_lib_app = library.get_app(id).await?;

    modify(new_lib_app, old_lib_app).await
}

pub(crate) async fn modify(new_lib_app: LibraryApp, old_lib_app: LibraryApp) -> Result<()> {
    match modify_process(new_lib_app.clone(), old_lib_app.clone()).await {
        Ok(_) => Ok(()),
        Err(err) => {
            let _ = uninstall(new_lib_app.clone()).await;
            let _ = fs::remove_dir_all(&new_lib_app.temp_path).await;
            Err(err)
        }
    }
}

async fn modify_process(mut new_lib_app: LibraryApp, old_lib_app: LibraryApp) -> Result<()> {
    new_lib_app.app.operation_status = Some(OperationStatus::Modifying);
    new_lib_app.update_manifest().await?;

    if old_lib_app.library_path != new_lib_app.library_path {
        copy_dir_recursive(
            old_lib_app.contents_path.clone(),
            new_lib_app.contents_path.clone(),
        )
        .await?;
    }

    if new_lib_app.app.exe_path.is_some() {
        if (old_lib_app.app.info.icon != new_lib_app.app.info.icon
            || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
            || old_lib_app.app.config.desktop_shortcut != new_lib_app.app.config.desktop_shortcut
            || old_lib_app.app.config.start_menu_shortcut
                != new_lib_app.app.config.start_menu_shortcut
            || old_lib_app.app.install_scope != new_lib_app.app.install_scope)
            && let Some(exe_path) = &new_lib_app.app.exe_path
        {
            let mut shell_link = ShellLink::new(new_lib_app.contents_path.join(exe_path))?;

            if new_lib_app.app.config.custom_icon
                && let Some(icon) = &new_lib_app.app.info.icon
            {
                shell_link.set_icon_location(Some(
                    convert_base64_to_ico(icon, &new_lib_app.install_path).await?,
                ));
            }

            if new_lib_app.app.config.desktop_shortcut {
                let _ = remove_desktop_shortcut(&old_lib_app.app.info.name).await;
                create_desktop_shortcut(&shell_link, &new_lib_app.app.info.name)?;
            }

            if new_lib_app.app.config.start_menu_shortcut {
                let _ =
                    remove_start_menu_shortcut(&old_lib_app.app.install_scope, &old_lib_app.app.id)
                        .await;
                create_start_menu_shortcut(
                    &shell_link,
                    &new_lib_app.app.install_scope,
                    &new_lib_app.app.id,
                    &new_lib_app.app.info.name,
                )
                .await?;
            }
        }

        if new_lib_app.app.config.registry_key {
            let _ = remove_registry_entries(&old_lib_app.app.id, &old_lib_app.app.install_scope);
            create_registry_entries(&new_lib_app.app, &new_lib_app.contents_path)?;
        }
    }

    if let Some(new_path) = &new_lib_app.app.config.path_entries {
        if let Some(old_path) = &old_lib_app.app.config.path_entries {
            let _ = remove_from_path(old_path, &old_lib_app.app.install_scope);
        }
        add_to_path(new_path, &new_lib_app.app.install_scope)?;
    }

    new_lib_app.app.operation_status = None;
    new_lib_app.update_manifest().await?;

    uninstall(old_lib_app).await?;

    Ok(())
}
