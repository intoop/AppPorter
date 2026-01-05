use appporter_shared::types::Scope;
use appporter_utils::{env::Env, shortcut};
use async_trait::async_trait;

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute};
use crate::{
    prelude::*,
    transaction::{TransactionError, TransactionResult},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShortcutTask {
    Create {
        shortcut_dir_path: ShortcutPath,
        shortcut_name: String,
        shortcut_icon_path: Option<String>,
        target_path: PathBuf,
    },
    Delete {
        shortcut_path: ShortcutPath,
        shortcut_name: String,
    },
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShortcutPath {
    Desktop,
    StartMenu { scope: Scope, id: String },
    Library,
    StartUp,
    Custom(PathBuf),
}

#[derive(Debug)]
struct ShortcutCreateCommit {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl TaskCommit for ShortcutCreateCommit {
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        shortcut::create_commit(self.handle)
            .map_err(|e| TransactionError::CreateShortcut(e.into()))?;
        Ok(())
    }
}

#[derive(Debug)]
struct ShortcutDeleteCommit {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl TaskCommit for ShortcutDeleteCommit {
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        shortcut::delete_commit(self.handle)
            .await
            .map_err(|e| TransactionError::DeleteShortcut(e.into()))?;
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for ShortcutTask {
    async fn prepare(&self) -> TransactionResult<Box<dyn TaskCommit>> {
        match self {
            ShortcutTask::Create {
                shortcut_dir_path,
                shortcut_name,
                shortcut_icon_path,
                target_path,
            } => {
                let handle = shortcut::create_prepare(
                    &shortcut_dir_path
                        .resolve()
                        .await
                        .ok_or(TransactionError::ResolveShortcutPath)?,
                    shortcut_name,
                    shortcut_icon_path.as_deref(),
                    target_path.to_str().ok_or(TransactionError::InvalidPath)?,
                )
                .map_err(|e| TransactionError::CreateShortcut(e.into()))?;
                Ok(Box::new(ShortcutCreateCommit { handle }))
            }
            ShortcutTask::Delete {
                shortcut_path,
                shortcut_name,
            } => {
                let handle = shortcut::delete_prepare(
                    shortcut_path
                        .resolve()
                        .await
                        .ok_or(TransactionError::ResolveShortcutPath)?,
                    shortcut_name,
                )
                .map_err(|e| TransactionError::DeleteShortcut(e.into()))?;
                Ok(Box::new(ShortcutDeleteCommit { handle }))
            }
        }
    }
}

#[derive(Debug)]
enum ShortcutInverseCommit {
    Delete { path: PathBuf },
    None,
}

#[async_trait]
impl TaskInverseCommit for ShortcutInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> TransactionResult<()> {
        match *self {
            ShortcutInverseCommit::Delete { path } => {
                if path.exists() {
                    tokio::fs::remove_file(&path)
                        .await
                        .map_err(|e| TransactionError::DeleteShortcut(e.into()))?;
                }
            }
            ShortcutInverseCommit::None => {}
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for ShortcutTask {
    async fn prepare_inverse(&self) -> TransactionResult<Box<dyn TaskInverseCommit>> {
        match self {
            ShortcutTask::Create {
                shortcut_dir_path,
                shortcut_name,
                ..
            } => {
                let path = shortcut_dir_path
                    .resolve()
                    .await
                    .ok_or(TransactionError::ResolveShortcutPath)?
                    .join(format!("{shortcut_name}.lnk"));

                if path.exists() {
                    Ok(Box::new(ShortcutInverseCommit::None))
                } else {
                    Ok(Box::new(ShortcutInverseCommit::Delete { path }))
                }
            }
            ShortcutTask::Delete { .. } => Ok(Box::new(ShortcutInverseCommit::None)),
        }
    }
}

impl ShortcutPath {
    async fn resolve(&self) -> Option<PathBuf> {
        match self {
            ShortcutPath::Desktop => dirs::desktop_dir(),
            ShortcutPath::StartMenu { scope, id } => Some({
                let env = Env::read().await.ok()?;
                match scope {
                    Scope::CurrentUser => PathBuf::from(format!(
                        r"{}:\Users\{}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                        env.system_drive_letter.to_string_lossy(),
                        env.username,
                        id,
                    )),
                    Scope::AllUsers => PathBuf::from(format!(
                        r"{}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                        env.system_drive_letter.to_string_lossy(),
                        id,
                    )),
                }
            }),
            ShortcutPath::Library => todo!(),
            ShortcutPath::StartUp => todo!(),
            ShortcutPath::Custom(path) => Some(path.clone()),
        }
    }
}
