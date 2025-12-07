use super::{transaction::{Transaction, Task}, utils::*};
use crate::{
    app::utils::InstallSource,
    core::{library::OperationStatus, utils::extract_archive_files},
    prelude::*,
};

#[command(async)]
#[specta]
pub(crate) async fn reinstall_id(
    id: &str,
    source: InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    reinstall(lib_app.clone(), source, app_handle).await
}

pub(crate) async fn reinstall(
    lib_app: LibraryApp,
    source: InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    lib_app.acquire_operation_lock().await?;
    
    let mut transaction = Transaction::new(lib_app.clone()).await?;

    transaction.add_task(Task::BackupManifest);
    transaction.add_task(Task::BackupContents);
    transaction.add_task(Task::UpdateOperationStatus(Some(OperationStatus::Reinstalling)));

    match reinstall_setup(&mut transaction, source, app_handle).await {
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

async fn reinstall_setup(
    transaction: &mut Transaction,
    source: InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    app_handle.emit("reinstall_progress", 1)?;

    let lib_app = transaction.lib_app().clone();
    
    if lib_app.contents_path.exists() {
        let temp_old_path = lib_app.backup_path.join("contents_old");
        safe_move_dir(lib_app.contents_path.clone(), temp_old_path).await?;
    }

    ensure_clean_dir(&lib_app.temp_path).await?;

    match source {
        InstallSource::Executable(ref path) => {
            let file_name = path
                .file_name()
                .ok_or_else(|| anyhow::anyhow!("Invalid executable path"))?;
            let target_path = lib_app.temp_path.join(file_name);
            fs::copy(path, &target_path).await?;
        }
        InstallSource::Archive(ref source_config) => {
            extract_archive_files(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                Some(&app_handle),
                lib_app.app.archive_password.as_deref(),
                "reinstall_progress",
            )
            .await?;
        }
        InstallSource::Folder(ref source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = fs::read_dir(&source_path).await?;

            while let Some(entry) = entries.next_entry().await? {
                let source = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source.is_dir() {
                    copy_dir_recursive(source.to_path_buf(), target.to_path_buf()).await?;
                } else {
                    fs::copy(&source, &target).await?;
                }
            }
        }
    }

    app_handle.emit("reinstall_progress", 99)?;

    transaction.add_task(Task::MoveToContents { from: lib_app.temp_path.clone() });

    app_handle.emit("reinstall_progress", 100)?;

    let lib_app_clone = transaction.lib_app().clone();
    super::repair(lib_app_clone.clone()).await?;

    transaction.add_task(Task::UpdateOperationStatus(None));
    transaction.add_task(Task::UpdateManifest);
    transaction.add_task(Task::CleanupBackup);

    app_handle.emit("reinstall_progress", 101)?;

    Ok(())
}
