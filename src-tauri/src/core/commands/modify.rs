use super::{
    transaction::{Task, Transaction},
    utils::*,
};
use crate::{core::library::OperationStatus, prelude::*};

#[command(async)]
#[specta]
pub(crate) async fn modify_id(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_lib_app = library.get_app(id).await?;

    modify(new_lib_app, old_lib_app).await
}

pub(crate) async fn modify(new_lib_app: LibraryApp, old_lib_app: LibraryApp) -> Result<()> {
    old_lib_app.acquire_operation_lock().await?;
    
    let mut transaction = Transaction::new(old_lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Modifying,
    )));

    match modify_setup(&mut transaction, new_lib_app.clone(), old_lib_app.clone()).await {
        Ok(_) => {
            transaction.execute().await?;
            old_lib_app.release_operation_lock().await;
            transaction.commit();
            Ok(())
        }
        Err(err) => {
            old_lib_app.release_operation_lock().await;
            Err(err)
        },
    }
}

async fn modify_setup(
    transaction: &mut Transaction,
    new_lib_app: LibraryApp,
    old_lib_app: LibraryApp,
) -> Result<()> {
    if old_lib_app.library_path != new_lib_app.library_path {
        ensure_clean_dir(&new_lib_app.temp_path).await?;

        transaction.add_task(Task::CopyDirRecursive {
            from: old_lib_app.backup_path.join("contents"),
            to: new_lib_app.temp_path.clone(),
        });
        transaction.add_task(Task::MoveToContents {
            from: new_lib_app.temp_path.clone(),
        });
    } else if old_lib_app.contents_path.exists() {
        let temp_old_path = old_lib_app.backup_path.join("contents_old");
        
        safe_move_dir(
            old_lib_app.contents_path.clone(),
            temp_old_path.clone(),
        )
        .await?;

        if let Err(e) = safe_move_dir(
            old_lib_app.backup_path.join("contents"),
            new_lib_app.contents_path.clone(),
        )
        .await
        {
            let _ = safe_move_dir(temp_old_path, old_lib_app.contents_path.clone()).await;
            return Err(e);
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
                transaction.add_task(Task::RemoveRegistry);
            }
            if new_lib_app.app.config.registry_key {
                transaction.add_task(Task::CreateRegistry);
            }
        }

        if needs_shortcut_update && let Some(_exe_path) = &new_lib_app.app.exe_path {
            if new_lib_app.app.config.custom_icon
                && let Some(icon) = &new_lib_app.app.info.icon
            {
                let _icon_path = convert_base64_to_ico(icon, &new_lib_app.install_path).await?;
            }

            if old_lib_app.app.config.desktop_shortcut {
                transaction.add_task(Task::RemoveDesktopShortcut);
            }
            if new_lib_app.app.config.desktop_shortcut {
                transaction.add_task(Task::CreateDesktopShortcut);
            }

            if old_lib_app.app.config.start_menu_shortcut {
                transaction.add_task(Task::RemoveStartMenuShortcut);
            }
            if new_lib_app.app.config.start_menu_shortcut {
                transaction.add_task(Task::CreateStartMenuShortcut);
            }
        }
    }

    if let Some(old_path) = &old_lib_app.app.config.path_entries {
        transaction.add_task(Task::RemoveFromPath {
            paths: old_path.clone(),
        });
    }
    if let Some(new_path) = &new_lib_app.app.config.path_entries {
        transaction.add_task(Task::AddToPath {
            paths: new_path.clone(),
        });
    }

    transaction.lib_app_mut().app = new_lib_app.app;
    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);
    transaction.add_task(Task::CleanupBackup);

    if old_lib_app.library_path != new_lib_app.library_path && old_lib_app.install_path.exists() {
        fs::remove_dir_all(&old_lib_app.install_path).await?;
    }

    Ok(())
}
