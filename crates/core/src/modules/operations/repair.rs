use app_porter_utils::icon;
use app_porter_utils::icon::IconError;

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepairError {
    #[error("Failed to start repair transaction")]
    StartTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to setup repair")]
    Setup(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to execute repair transaction")]
    ExecuteTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to decode icon from base64")]
    DecodeIcon(#[source] IconError),
}

pub type RepairResult<T> = Result<T, RepairError>;

pub async fn repair(lib_app: LibraryApp) -> RepairResult<()> {
    let mut transaction = Transaction::new(lib_app.clone())
        .await
        .map_err(|e| RepairError::StartTransaction(Box::new(e)))?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Repairing,
    )));

    match repair_setup(&mut transaction)
        .await
        .map_err(|e| RepairError::Setup(Box::new(e)))
    {
        Ok(()) => {
            transaction
                .execute()
                .await
                .map_err(|e| RepairError::ExecuteTransaction(Box::new(e)))?;
            transaction.commit();
            Ok(())
        }
        Err(err) => {
            transaction.abort().await;
            Err(err)
        }
    }
}

async fn repair_setup(transaction: &mut Transaction) -> RepairResult<()> {
    let lib_app = transaction.lib_app().clone();

    if let Some(_exe_path) = &lib_app.app.exe_path {
        transaction.add_task(Task::RemoveDesktopShortcut);
        transaction.add_task(Task::RemoveStartMenuShortcut);
        transaction.add_task(Task::RemoveRegistry);

        if lib_app.app.config.custom_icon
            && let Some(icon) = &lib_app.app.info.icon
        {
            icon::from_base64(icon, &lib_app.install_path)
                .await
                .map_err(RepairError::DecodeIcon)?;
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
