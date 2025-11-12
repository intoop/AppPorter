use mslnk::ShellLink;

use super::utils::*;
use crate::{core::library::OperationStatus, prelude::*};

#[command(async)]
#[specta]
pub(crate) async fn uninstall_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    uninstall(lib_app).await
}

pub(crate) async fn uninstall(lib_app: LibraryApp) -> Result<()> {
    let mut lib_app = lib_app.clone();

    lib_app.app.operation_status = Some(OperationStatus::Uninstalling);
    lib_app.update_manifest().await?;

    match uninstall_process(lib_app.clone()).await {
        Ok(_) => {
            let _ = cleanup_dir(&lib_app.backup_path).await;
            Ok(())
        }
        Err(err) => {
            if lib_app.backup_path.exists() {
                let _ = restore_from_backup(&lib_app).await;
            }
            Err(err)
        }
    }
}

async fn restore_from_backup(lib_app: &LibraryApp) -> Result<()> {
    if lib_app.backup_path.exists() {
        if lib_app.backup_path.join("contents").exists() {
            if lib_app.contents_path.exists() {
                let _ = fs::remove_dir_all(&lib_app.contents_path).await;
            }
            fs::rename(
                &lib_app.backup_path.join("contents"),
                &lib_app.contents_path,
            )
            .await?;
        }

        if let Some(exe_path) = &lib_app.app.exe_path {
            let mut shell_link = ShellLink::new(lib_app.contents_path.join(exe_path))?;

            if lib_app.app.config.custom_icon
                && let Some(icon) = &lib_app.app.info.icon
            {
                shell_link.set_icon_location(Some(
                    convert_base64_to_ico(icon, &lib_app.install_path).await?,
                ));
            }

            if lib_app.app.config.desktop_shortcut {
                create_desktop_shortcut(&shell_link, &lib_app.app.info.name)?;
            }

            if lib_app.app.config.start_menu_shortcut {
                create_start_menu_shortcut(
                    &shell_link,
                    &lib_app.app.install_scope,
                    &lib_app.app.id,
                    &lib_app.app.info.name,
                )
                .await?;
            }

            if lib_app.app.config.registry_key {
                create_registry_entries(&lib_app.app, &lib_app.contents_path)?;
            }
        }

        if let Some(path) = &lib_app.app.config.path_entries {
            add_to_path(path, &lib_app.app.install_scope)?;
        }

        cleanup_dir(&lib_app.backup_path).await?;
    }

    let mut restored_lib_app = lib_app.clone();
    restored_lib_app.app.operation_status = None;
    restored_lib_app.update_manifest().await?;

    Ok(())
}

async fn uninstall_process(lib_app: LibraryApp) -> Result<()> {
    ensure_clean_dir(&lib_app.backup_path).await?;

    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    fs::write(
        &backup_manifest_path,
        serde_json::to_string_pretty(&lib_app.app)?,
    )
    .await?;

    if lib_app.contents_path.exists() {
        let backup_contents = lib_app.backup_path.join("contents");
        fs::rename(&lib_app.contents_path, &backup_contents).await?;
    }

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

    cleanup_dir(&lib_app.backup_path).await?;

    if lib_app.install_path.exists() {
        fs::remove_dir_all(lib_app.install_path).await?;
    }

    Ok(())
}
