use async_trait::async_trait;
use utils::windows::archive;

use crate::{
    prelude::*,
    transaction::{
        progress,
        tasks::{Handle, Task, TaskDirection, impl_category},
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Archive {
    #[serde(rename = "archive.extract")]
    Extract(Extract),
}
impl_category!(Archive { Extract });

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct Extract {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}

#[async_trait]
impl Task for Extract {
    fn progress(&self) -> bool {
        self.direction.unwrap_or_default() == TaskDirection::Forward
    }

    async fn get_rollback_task(&self) -> Result<Box<dyn Task>> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let existed_before = self.destination_path.exists();
                Ok(Box::new(Extract {
                    direction: Some(TaskDirection::Inverse),
                    archive_path: PathBuf::default(),
                    destination_path: self.destination_path.clone(),
                    password: Some(serde_json::to_string(&existed_before)?),
                }))
            }
            TaskDirection::Inverse => {
                let existed_before = self
                    .password
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<bool>(s).ok())
                    .unwrap_or(false);

                if existed_before {
                    Ok(Box::new(Extract {
                        direction: None,
                        archive_path: self.archive_path.clone(),
                        destination_path: self.destination_path.clone(),
                        password: None,
                    }))
                } else {
                    Ok(Box::new(Extract {
                        direction: None,
                        archive_path: PathBuf::default(),
                        destination_path: PathBuf::default(),
                        password: None,
                    }))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<Box<dyn Handle>> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let handle = archive::extract_all(
                    &self.archive_path,
                    &self.destination_path,
                    &progress::SENDER.get(),
                    self.password.as_deref(),
                )
                .await
                .with_context(|| {
                    format!("Failed to extract archive {}", self.archive_path.display())
                })?;
                Ok(Box::new(ExtractForwardHandle { handle }))
            }
            TaskDirection::Inverse => {
                let existed_before = self
                    .password
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<bool>(s).ok())
                    .unwrap_or(true);
                Ok(Box::new(ExtractInverseHandle {
                    existed_before,
                    destination_path: self.destination_path.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct ExtractForwardHandle {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl Handle for ExtractForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to extract archive")?;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct ExtractInverseHandle {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl Handle for ExtractInverseHandle {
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
