use mslnk::ShellLink;

use super::utils::*;
use crate::{
    core::library::{App, OperationStatus},
    prelude::*,
};

#[command(async)]
#[specta]
pub(crate) async fn modify_id(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_lib_app = library.get_app(id).await?;

    modify(new_lib_app, old_lib_app).await
}

pub(crate) async fn modify(new_lib_app: LibraryApp, old_lib_app: LibraryApp) -> Result<()> {
    ensure_clean_dir(&old_lib_app.backup_path).await?;

    let backup_manifest_path = old_lib_app.backup_path.join("manifest_backup.json");
    fs::write(
        &backup_manifest_path,
        serde_json::to_string_pretty(&old_lib_app.app)?,
    )
    .await?;

    if old_lib_app.contents_path.exists() {
        copy_dir_recursive(
            old_lib_app.contents_path.clone(),
            old_lib_app.backup_path.join("contents"),
        )
        .await?;
    }

    let mut new_lib_app_with_status = new_lib_app.clone();
    new_lib_app_with_status.app.operation_status = Some(OperationStatus::Modifying);
    new_lib_app_with_status.update_manifest().await?;

    match modify_process(new_lib_app.clone(), old_lib_app.clone()).await {
        Ok(_) => {
            let _ = cleanup_dir(&old_lib_app.backup_path).await;
            Ok(())
        }
        Err(err) => {
            let _ = cleanup_dir(&new_lib_app.temp_path).await;

            if old_lib_app.backup_path.exists() {
                let _ = restore_from_backup(&old_lib_app).await;
            }

            Err(err)
        }
    }
}

async fn restore_from_backup(lib_app: &LibraryApp) -> Result<()> {
    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    if backup_manifest_path.exists()
        && let Ok(backup_content) = fs::read_to_string(&backup_manifest_path).await
        && let Ok(old_app) = serde_json::from_str::<App>(&backup_content)
    {
        let mut restored_lib_app = LibraryApp::from(old_app, &lib_app.library_path).await?;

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

        restored_lib_app.app.operation_status = None;
        restored_lib_app.update_manifest().await?;
    }

    if lib_app.backup_path.exists() {
        cleanup_dir(&lib_app.backup_path).await?;
    }

    Ok(())
}

async fn modify_process(mut new_lib_app: LibraryApp, old_lib_app: LibraryApp) -> Result<()> {
    if old_lib_app.library_path != new_lib_app.library_path {
        ensure_clean_dir(&new_lib_app.temp_path).await?;

        copy_dir_recursive(
            old_lib_app.backup_path.join("contents"),
            new_lib_app.temp_path.clone(),
        )
        .await?;

        fs::rename(&new_lib_app.temp_path, &new_lib_app.contents_path).await?;
    } else if old_lib_app.contents_path.exists() {
        let temp_old_path = old_lib_app.backup_path.join("contents_old");
        fs::rename(&old_lib_app.contents_path, &temp_old_path).await?;

        if let Err(e) = fs::rename(
            &old_lib_app.backup_path.join("contents"),
            &new_lib_app.contents_path,
        )
        .await
        {
            let _ = fs::rename(&temp_old_path, &old_lib_app.contents_path).await;
            return Err(e.into());
        }

        copy_dir_recursive(
            new_lib_app.contents_path.clone(),
            old_lib_app.backup_path.join("contents"),
        )
        .await?;
    }

    if new_lib_app.app.exe_path.is_some() {
        let needs_shortcut_update = old_lib_app.app.info.icon != new_lib_app.app.info.icon
            || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
            || old_lib_app.app.config.desktop_shortcut != new_lib_app.app.config.desktop_shortcut
            || old_lib_app.app.config.start_menu_shortcut
                != new_lib_app.app.config.start_menu_shortcut
            || old_lib_app.app.install_scope != new_lib_app.app.install_scope;

        let needs_registry_update = old_lib_app.app.config.registry_key
            != new_lib_app.app.config.registry_key
            || old_lib_app.app.install_scope != new_lib_app.app.install_scope;

        if needs_registry_update {
            if old_lib_app.app.config.registry_key {
                remove_registry_entries(&old_lib_app.app.id, &old_lib_app.app.install_scope)?;
            }
            if new_lib_app.app.config.registry_key {
                create_registry_entries(&new_lib_app.app, &new_lib_app.contents_path)?;
            }
        }

        if needs_shortcut_update && let Some(exe_path) = &new_lib_app.app.exe_path {
            let mut shell_link = ShellLink::new(new_lib_app.contents_path.join(exe_path))?;

            if new_lib_app.app.config.custom_icon
                && let Some(icon) = &new_lib_app.app.info.icon
            {
                shell_link.set_icon_location(Some(
                    convert_base64_to_ico(icon, &new_lib_app.install_path).await?,
                ));
            }

            if old_lib_app.app.config.desktop_shortcut {
                remove_desktop_shortcut(&old_lib_app.app.info.name).await?;
            }
            if new_lib_app.app.config.desktop_shortcut {
                create_desktop_shortcut(&shell_link, &new_lib_app.app.info.name)?;
            }

            if old_lib_app.app.config.start_menu_shortcut {
                remove_start_menu_shortcut(&old_lib_app.app.install_scope, &old_lib_app.app.id)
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

    if let Some(old_path) = &old_lib_app.app.config.path_entries {
        remove_from_path(old_path, &old_lib_app.app.install_scope)?;
    }
    if let Some(new_path) = &new_lib_app.app.config.path_entries {
        add_to_path(new_path, &new_lib_app.app.install_scope)?;
    }

    new_lib_app.app.operation_status = None;
    new_lib_app.update_manifest().await?;

    cleanup_dir(&old_lib_app.backup_path).await?;

    if old_lib_app.library_path != new_lib_app.library_path && old_lib_app.install_path.exists() {
        fs::remove_dir_all(&old_lib_app.install_path).await?;
    }

    Ok(())
}
