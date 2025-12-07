use super::{transaction::{Transaction, Task}, utils::*};
use crate::{
    core::library::OperationStatus,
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
    lib_app.acquire_operation_lock().await?;
    
    let mut transaction = Transaction::new(lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::UpdateOperationStatus(Some(OperationStatus::Repairing)));

    match repair_setup(&mut transaction).await {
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

async fn repair_setup(transaction: &mut Transaction) -> Result<()> {
    let lib_app = transaction.lib_app().clone();
    
    if let Some(_exe_path) = &lib_app.app.exe_path {
        transaction.add_task(Task::RemoveDesktopShortcut);
        transaction.add_task(Task::RemoveStartMenuShortcut);
        transaction.add_task(Task::RemoveRegistry);

        if lib_app.app.config.custom_icon
            && let Some(icon) = &lib_app.app.info.icon
        {
            let _icon_path = convert_base64_to_ico(icon, &lib_app.install_path).await?;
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
        transaction.add_task(Task::RemoveFromPath { paths: path.clone() });
        transaction.add_task(Task::AddToPath { paths: path.clone() });
    }

    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);

    Ok(())
}
