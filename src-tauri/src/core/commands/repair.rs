use mslnk::ShellLink;

use super::utils::*;
use crate::{
    core::library::{App, OperationStatus},
    prelude::*,
};

#[command(async)]
#[specta]
pub(crate) async fn repair_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    repair(lib_app.clone()).await
}

pub(crate) async fn repair(lib_app: LibraryApp) -> Result<()> {
    let mut lib_app = lib_app.clone();

    lib_app.app.operation_status = Some(OperationStatus::Repairing);
    lib_app.update_manifest().await?;

    ensure_clean_dir(&lib_app.backup_path).await?;

    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    fs::write(
        &backup_manifest_path,
        serde_json::to_string_pretty(&lib_app.app)?,
    )
    .await?;

    match repair_process(lib_app.clone()).await {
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
    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    if backup_manifest_path.exists()
        && let Ok(backup_content) = fs::read_to_string(&backup_manifest_path).await
        && let Ok(old_app) = serde_json::from_str::<App>(&backup_content)
        && let Ok(mut restored_lib_app) = LibraryApp::from(old_app, &lib_app.library_path).await
    {
        restored_lib_app.app.operation_status = None;
        restored_lib_app.update_manifest().await?;
    }

    if lib_app.backup_path.exists() {
        cleanup_dir(&lib_app.backup_path).await?;
    }

    Ok(())
}

async fn repair_process(mut lib_app: LibraryApp) -> Result<()> {
    if let Some(exe_path) = &lib_app.app.exe_path {
        let _ = remove_desktop_shortcut(&lib_app.app.info.name).await;
        let _ = remove_start_menu_shortcut(&lib_app.app.install_scope, &lib_app.app.id).await;
        let _ = remove_registry_entries(&lib_app.app.id, &lib_app.app.install_scope);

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
        let _ = remove_from_path(path, &lib_app.app.install_scope);
        add_to_path(path, &lib_app.app.install_scope)?;
    }

    lib_app.app.operation_status = None;
    lib_app.update_manifest().await?;

    Ok(())
}
