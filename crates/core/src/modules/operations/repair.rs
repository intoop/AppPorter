use app_porter_utils::icon;

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

pub async fn repair(lib_app: LibraryApp) -> Result<()> {
    let mut transaction = Transaction::new(lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Repairing,
    )));

    match repair_setup(&mut transaction).await {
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

async fn repair_setup(transaction: &mut Transaction) -> Result<()> {
    let lib_app = transaction.lib_app().clone();

    if let Some(_exe_path) = &lib_app.app.exe_path {
        transaction.add_task(Task::RemoveDesktopShortcut);
        transaction.add_task(Task::RemoveStartMenuShortcut);
        transaction.add_task(Task::RemoveRegistry);

        if lib_app.app.config.custom_icon
            && let Some(icon) = &lib_app.app.info.icon
        {
            icon::from_base64(icon, &lib_app.install_path).await?;
        }

        if lib_app.app.config.desktop_shortcut {
            transaction.add_task(Task::CreateDesktopShortcut);
        }

        if lib_app.app.config.start_menu_shortcut {
            transaction.add_task(Task::CreateStartMenuShortcut);
        }

        if lib_app.app.config.registry_key {
            transaction.add_task(Task::CreateRegistry);
        }
    }

    if let Some(path) = &lib_app.app.config.path_entries {
        transaction.add_task(Task::RemoveFromPath {
            paths: path.clone(),
        });
        transaction.add_task(Task::AddToPath {
            paths: path.clone(),
        });
    }

    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);

    Ok(())
}
