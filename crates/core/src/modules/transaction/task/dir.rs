use appporter_utils::atomic_fs;

use super::*;
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DirTask {
    Copy { from: PathBuf, to: PathBuf },
    Move { from: PathBuf, to: PathBuf },
    Delete { path: PathBuf },
}

impl DirTask {
    pub(super) async fn execute(&self) -> TransactionResult<()> {
        match self {
            DirTask::Copy { from, to } => {
                if from.exists() {
                    atomic_fs::async_copy_dir(&from, &to)
                        .await
                        .map_err(|source| TransactionError::CopyDir {
                            from: from.clone(),
                            to: to.clone(),
                            source,
                        })?;
                }
                Ok(())
            }
            DirTask::Move { from, to } => {
                if from.exists() {
                    atomic_fs::async_move_dir(&from, &to)
                        .await
                        .map_err(|source| TransactionError::MoveDir {
                            from: from.clone(),
                            to: to.clone(),
                            source,
                        })?;
                }
                Ok(())
            }
            DirTask::Delete { path } => {
                if path.exists() {
                    atomic_fs::async_delete_dir(&path).await.map_err(|source| {
                        TransactionError::DeleteDir {
                            path: path.clone(),
                            source,
                        }
                    })?;
                }
                Ok(())
            }
        }
    }
}
