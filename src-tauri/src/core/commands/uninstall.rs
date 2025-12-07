use super::{transaction::{Task, Transaction}, utils::*};
use crate::{core::library::OperationStatus, prelude::*};

#[command(async)]
#[specta]
pub(crate) async fn uninstall_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    uninstall(lib_app).await
}

pub(crate) async fn uninstall(lib_app: LibraryApp) -> Result<()> {
    lib_app.acquire_operation_lock().await?;
    
    let mut transaction = Transaction::new(lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Uninstalling,
    )));

    match uninstall_setup(&mut transaction).await {
        Ok(_) => {
            transaction.execute().await?;
            lib_app.release_operation_lock().await;
            transaction.commit();
            Ok(())
        }
        Err(err) => {
            lib_app.release_operation_lock().await;
            Err(err)
        },
    }
}

async fn uninstall_setup(transaction: &mut Transaction) -> Result<()> {
    let lib_app = transaction.lib_app().clone();

    if lib_app.contents_path.exists() {
        let backup_contents = lib_app.backup_path.join("contents");
        safe_move_dir(lib_app.contents_path.clone(), backup_contents).await?;
    }

    if lib_app.app.exe_path.is_some() {
        if lib_app.app.config.desktop_shortcut {
            transaction.add_task(Task::RemoveDesktopShortcut);
        }

        if lib_app.app.config.start_menu_shortcut {
            transaction.add_task(Task::RemoveStartMenuShortcut);
        }

        if lib_app.app.config.registry_key {
            transaction.add_task(Task::RemoveRegistry);
        }
    }

    if let Some(path) = &lib_app.app.config.path_entries {
        transaction.add_task(Task::RemoveFromPath {
            paths: path.clone(),
        });
    }

    transaction.add_task(Task::CleanupBackup);
    transaction.add_task(Task::RemoveInstallPath);

    Ok(())
}
