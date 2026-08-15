use crate::{
    prelude::*,
    resource::windows::fs::link::Type,
    task::{Handle, HandleKind, Kind, Task, windows::fs::dir},
    transaction::progress::TaskProgressWeight,
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Create {
    pub(crate) r#type: Type,
    pub(crate) path: PathBuf,
    pub(crate) target: PathBuf,
}
#[async_trait]
impl Kind for Create {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.03,
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if std::fs::symlink_metadata(&self.path).is_ok() {
            let backup = dir::take_backup(&self.path)?;
            Ok(Some(Task::FsDirMove(dir::Move {
                from: backup,
                to: self.path,
            })))
        } else {
            Ok(Some(Task::FsLinkDelete(Delete { path: self.path })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let handle = tokio::task::spawn_blocking(move || -> Result<CreateHandle> {
            let parent_path = self
                .path
                .parent()
                .ok_code(Error::ParentDirectoryUnavailable)?;
            std::fs::create_dir_all(parent_path)?;
            let file_name = self.path.file_name().ok_code(Error::FileNameUnavailable)?;

            let temp_dir = tempfile::TempDir::new_in(parent_path)?;
            let temp_link = temp_dir.path().join(file_name);

            match self.r#type {
                Type::Shortcut => lnks::Shortcut::new(&self.target).save(&temp_link)?,
                Type::SymlinkFile => std::os::windows::fs::symlink_file(&self.target, &temp_link)?,
                Type::SymlinkDir => std::os::windows::fs::symlink_dir(&self.target, &temp_link)?,
            }

            Ok(CreateHandle {
                temp_dir,
                temp_link,
                dest: self.path,
            })
        })
        .await??;
        Ok(Handle::FsLinkCreate(Box::from(handle)))
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    temp_dir: tempfile::TempDir,
    temp_link: PathBuf,
    dest: PathBuf,
}
#[async_trait]
impl HandleKind for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            if std::fs::symlink_metadata(&self.dest).is_ok() {
                let parent_path = self
                    .dest
                    .parent()
                    .ok_code(Error::ParentDirectoryUnavailable)?;
                let file_name = self.dest.file_name().ok_code(Error::FileNameUnavailable)?;
                let old_temp_dir = tempfile::Builder::new()
                    .prefix(".delete_")
                    .tempdir_in(parent_path)?;
                std::fs::rename(&self.dest, old_temp_dir.path().join(file_name))?;
            }
            std::fs::rename(&self.temp_link, &self.dest)?;
            drop(self.temp_dir);
            Ok(())
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Delete {
    pub(crate) path: PathBuf,
}
#[async_trait]
impl Kind for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.03,
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if std::fs::symlink_metadata(&self.path).is_ok() {
            let backup = dir::take_backup(&self.path)?;
            Ok(Some(Task::FsDirMove(dir::Move {
                from: backup,
                to: self.path,
            })))
        } else {
            Ok(None)
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let handle = tokio::task::spawn_blocking(move || -> Result<DeleteHandle> {
            if std::fs::symlink_metadata(&self.path).is_err() {
                return Ok(DeleteHandle { temp_dir: None });
            }

            let parent_path = self
                .path
                .parent()
                .ok_code(Error::ParentDirectoryUnavailable)?;
            let file_name = self.path.file_name().ok_code(Error::FileNameUnavailable)?;

            let temp_dir = tempfile::Builder::new()
                .prefix(".delete_")
                .tempdir_in(parent_path)?;

            std::fs::rename(&self.path, temp_dir.path().join(file_name))?;

            Ok(DeleteHandle {
                temp_dir: Some(temp_dir),
            })
        })
        .await??;
        Ok(Handle::FsLinkDelete(Box::from(handle)))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    temp_dir: Option<tempfile::TempDir>,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(temp_dir) = self.temp_dir {
            tokio::task::spawn_blocking(move || std::fs::remove_dir_all(temp_dir.path())).await??;
        }
        Ok(())
    }
}
