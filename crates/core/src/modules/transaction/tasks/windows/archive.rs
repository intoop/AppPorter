use async_trait::async_trait;
use utils::archive;

use super::{Forward, HandleForwardEnum, HandleInverseEnum, Inverse, Task, TaskCommit, progress};
use crate::{
    prelude::*,
    transaction::tasks::{Category, CategoryEnum, Handle, Mode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Archive<M: Mode> {
    #[serde(rename = "archive.extract")]
    Extract(Extract<M>),
}

impl Category<Forward> for Archive<Forward> {
    fn resolve(self) -> Box<dyn Task<Forward>> {
        match self {
            Archive::Extract(task) => Box::new(task),
        }
    }
}

impl Category<Inverse> for Archive<Inverse> {
    fn resolve(self) -> Box<dyn Task<Inverse>> {
        match self {
            Archive::Extract(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct Extract<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}

#[async_trait]
impl Task<Forward> for Extract<Forward> {
    fn progress(&self) -> bool {
        true
    }
    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let existed_before = self.destination_path.exists();
        Ok(CategoryEnum::Archive(Archive::Extract(Extract {
            task_mode: std::marker::PhantomData,
            archive_path: PathBuf::default(),
            destination_path: self.destination_path.clone(),
            password: Some(serde_json::to_string(&existed_before)?),
        })))
    }
    async fn prepare(&self) -> Result<Handle<Forward>> {
        let handle = archive::extract_all(
            &self.archive_path,
            &self.destination_path,
            &progress::SENDER.get(),
            self.password.as_deref(),
        )
        .await
        .with_context(|| format!("Failed to extract archive {}", self.archive_path.display()))?;
        Ok(HandleForwardEnum::ArchiveExtract(ExtractForwardHandle {
            handle,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct ExtractForwardHandle {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl TaskCommit<Forward> for ExtractForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to extract archive")?;
        Ok(())
    }
}

#[async_trait]
impl Task<Inverse> for Extract<Inverse> {
    fn progress(&self) -> bool {
        false
    }
    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        let existed_before = self
            .password
            .as_deref()
            .and_then(|s| serde_json::from_str::<bool>(s).ok())
            .unwrap_or(false);

        if existed_before {
            Ok(CategoryEnum::Archive(Archive::Extract(Extract {
                task_mode: std::marker::PhantomData,
                archive_path: self.archive_path.clone(),
                destination_path: self.destination_path.clone(),
                password: None,
            })))
        } else {
            Ok(CategoryEnum::Archive(Archive::Extract(Extract {
                task_mode: std::marker::PhantomData,
                archive_path: PathBuf::default(),
                destination_path: PathBuf::default(),
                password: None,
            })))
        }
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        let existed_before = self
            .password
            .as_deref()
            .and_then(|s| serde_json::from_str::<bool>(s).ok())
            .unwrap_or(true);
        Ok(HandleInverseEnum::ArchiveExtract(ExtractInverseHandle {
            existed_before,
            destination_path: self.destination_path.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct ExtractInverseHandle {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl TaskCommit<Inverse> for ExtractInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if !self.existed_before && self.destination_path.exists() {
            let path = self.destination_path.clone();
            tokio::task::spawn_blocking(move || {
                (if path.is_dir() {
                    std::fs::remove_dir_all(&path)
                } else {
                    std::fs::remove_file(&path)
                })
                .with_context(|| format!("Failed to delete directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}
