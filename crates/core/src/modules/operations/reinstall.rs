use app_porter_utils::{archive, atomic_fs, folder, validation::InstallSource};

use crate::{
    library::OperationStatus,
    prelude::*,
    utils::transaction::{Task, Transaction},
};

pub async fn reinstall(
    lib_app: LibraryApp,
    source: InstallSource,
    tx: &OptionalSender<u32>,
) -> Result<()> {
    let mut transaction = Transaction::new(lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(
        OperationStatus::Reinstalling,
    )));

    match reinstall_setup(&mut transaction, source, tx).await {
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

async fn reinstall_setup(
    transaction: &mut Transaction,
    source: InstallSource,
    tx: &OptionalSender<u32>,
) -> Result<()> {
    tx.send(1).await?;

    let lib_app = transaction.lib_app().clone();

    if lib_app.contents_path.exists() {
        let temp_old_path = lib_app
            .backup_path
            .join(format!("contents_old_{}", uuid::Uuid::new_v4()));
        atomic_fs::async_move_dir(&lib_app.contents_path, &temp_old_path).await?;
    }

    folder::clean(&lib_app.temp_path).await?;

    match source {
        InstallSource::Executable(ref path) => {
            let file_name = path
                .file_name()
                .ok_or_else(|| err!("Invalid executable path"))?;
            let target_path = lib_app.temp_path.join(file_name);
            atomic_fs::async_copy(path, &target_path).await?;
        }
        InstallSource::Archive(ref source_config) => {
            archive::extract(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                tx,
                lib_app.app.archive_password.as_deref(),
            )
            .await?;
        }
        InstallSource::Folder(ref source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = tokio::fs::read_dir(&source_path).await?;

            while let Some(entry) = entries.next_entry().await? {
                let source = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source.is_dir() {
                    atomic_fs::async_copy_dir(&source, &target).await?;
                } else {
                    atomic_fs::async_copy(&source, &target).await?;
                }
            }
        }
    }

    tx.send(99).await?;

    transaction.add_task(Task::MoveToContents {
        from: lib_app.temp_path.clone(),
    });

    tx.send(100).await?;

    let lib_app_clone = transaction.lib_app().clone();
    super::repair(lib_app_clone.clone()).await?;

    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);
    transaction.add_task(Task::CleanupBackup);

    tx.send(101).await?;

    Ok(())
}
