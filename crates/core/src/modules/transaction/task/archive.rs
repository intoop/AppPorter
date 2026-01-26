use appporter_utils::archive;
use async_trait::async_trait;

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute, progress};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Archive {
    #[serde(rename = "archive.extract")]
    Extract {
        archive_path: PathBuf,
        destination_path: PathBuf,
        password: Option<String>,
    },
}

#[derive(Debug)]
struct ExtractCommit {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl TaskCommit for ExtractCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to extract archive")?;
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for Archive {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        match self {
            Archive::Extract {
                archive_path,
                destination_path,
                password,
            } => {
                let handle = archive::extract_all(
                    archive_path,
                    destination_path,
                    &progress::SENDER.get(),
                    password.as_deref(),
                )
                .await
                .with_context(|| format!("Failed to extract archive {}", archive_path.display()))?;
                Ok(Box::new(ExtractCommit { handle }))
            }
        }
    }
}

#[derive(Debug)]
struct InverseCommit {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl TaskInverseCommit for InverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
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

#[async_trait]
impl TaskInverseExecute for Archive {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            Archive::Extract {
                destination_path, ..
            } => Ok(Box::new(InverseCommit {
                existed_before: destination_path.exists(),
                destination_path: destination_path.clone(),
            })),
        }
    }
}
