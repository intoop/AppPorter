use appporter_utils::{folder, folder::FolderError, icon, icon::IconError};
use thiserror::Error;

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

#[derive(Debug, Error)]
pub enum ModifyError {
    #[error("Failed to start modify transaction")]
    StartTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to setup modify")]
    Setup(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to execute modify transaction")]
    ExecuteTransaction(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Failed to clean temp path")]
    CleanTemp(#[source] FolderError),
    #[error("Failed to decode icon from base64")]
    DecodeIcon(#[source] IconError),
}

pub type ModifyResult<T> = Result<T, ModifyError>;

pub async fn modify(new_lib_app: LibraryApp, old_lib_app: LibraryApp) -> ModifyResult<()> {
    let mut transaction = Transaction::new(old_lib_app.clone())
        .await
        .map_err(|e| ModifyError::StartTransaction(Box::new(e)))?;

    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Modifying,
    )));

    match modify_setup(&mut transaction, new_lib_app.clone(), old_lib_app.clone())
        .await
        .map_err(|e| ModifyError::Setup(Box::new(e)))
    {
        Ok(()) => {
            transaction
                .execute()
                .await
                .map_err(|e| ModifyError::ExecuteTransaction(Box::new(e)))?;
            transaction.commit();
            Ok(())
        }
        Err(err) => {
            transaction.abort().await;
            Err(err)
        }
    }
}

async fn modify_setup(
    transaction: &mut Transaction,
    new_lib_app: LibraryApp,
    old_lib_app: LibraryApp,
) -> ModifyResult<()> {
    if old_lib_app.library_path != new_lib_app.library_path {
        folder::clean(&new_lib_app.temp_path)
            .await
            .map_err(ModifyError::CleanTemp)?;

        transaction.add_task(Task::CopyDirRecursive {
            from: old_lib_app.contents_path.clone(),
            to: new_lib_app.temp_path.clone(),
        });
        transaction.add_task(Task::MoveToContents {
            from: new_lib_app.temp_path.clone(),
        });
    } else if old_lib_app.contents_path.exists() {
    }

    if new_lib_app.app.exe_path.is_some() {
        let needs_shortcut_update = old_lib_app.app.info.icon != new_lib_app.app.info.icon
            || old_lib_app.app.config.custom_icon != new_lib_app.app.config.custom_icon
            || old_lib_app.app.config.desktop_shortcut != new_lib_app.app.config.desktop_shortcut
            || old_lib_app.app.config.start_menu_shortcut
                != new_lib_app.app.config.start_menu_shortcut
            || old_lib_app.app.scope != new_lib_app.app.scope;

        let needs_registry_update = old_lib_app.app.config.registry_key
            != new_lib_app.app.config.registry_key
            || old_lib_app.app.scope != new_lib_app.app.scope;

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
                let _icon_path = icon::from_base64(icon, &new_lib_app.install_path)
                    .await
                    .map_err(ModifyError::DecodeIcon)?;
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

    if old_lib_app.library_path != new_lib_app.library_path && old_lib_app.install_path.exists() {
        tokio::fs::remove_dir_all(&old_lib_app.install_path)
            .await
            .map_err(|e| {
                ModifyError::Setup(Box::new(std::io::Error::other(format!(
                    "Failed to remove old install path: {e}"
                ))))
            })?;
    }

    Ok(())
}
