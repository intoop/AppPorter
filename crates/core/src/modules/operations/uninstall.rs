use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

pub async fn uninstall(lib_app: LibraryApp) -> Result<()> {
    let mut transaction = Transaction::new(lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Uninstalling,
    )));

    match uninstall_setup(&mut transaction).await {
        Ok(()) => {
            transaction.execute().await?;
            transaction.commit();
            Ok(())
        }
        Err(err) => {
            transaction.abort().await;
            Err(err)
        }
    }
}

#[allow(clippy::unused_async)]
async fn uninstall_setup(transaction: &mut Transaction) -> Result<()> {
    let lib_app = transaction.lib_app().clone();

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

    transaction.add_task(Task::RemoveContents);
    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);
    transaction.add_task(Task::CleanupBackup);
    transaction.add_task(Task::RemoveInstallPath);

    Ok(())
}
