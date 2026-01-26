use appporter_utils::{
    shortcut,
    system_info::{get_system_drive_letter, get_username},
};
use async_trait::async_trait;

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Shortcut {
    #[serde(rename = "shortcut.create")]
    Create {
        shortcut_dir_path: ShortcutPath,
        shortcut_name: String,
        shortcut_icon_path: Option<String>,
        target_path: PathBuf,
    },
    #[serde(rename = "shortcut.delete")]
    Delete {
        shortcut_path: ShortcutPath,
        shortcut_name: String,
    },
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutPath {
    Desktop,
    StartMenu { scope: Scope, id: String },
    Library,
    StartUp,
    Custom(PathBuf),
}

#[derive(Debug)]
struct CreateCommit {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl TaskCommit for CreateCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().context("Failed to create shortcut")?;
        Ok(())
    }
}

#[derive(Debug)]
struct DeleteCommit {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl TaskCommit for DeleteCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            h.commit().await.context("Failed to delete shortcut")?;
        }
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for Shortcut {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        match self {
            Shortcut::Create {
                shortcut_dir_path,
                shortcut_name,
                shortcut_icon_path,
                target_path,
            } => {
                let resolved_dir = shortcut_dir_path
                    .resolve()
                    .context("Failed to resolve shortcut path")?;

                let handle = shortcut::create(
                    &resolved_dir,
                    shortcut_name,
                    shortcut_icon_path.as_deref(),
                    target_path,
                )
                .with_context(|| {
                    format!(
                        "Failed to prepare shortcut creation for {} in {}",
                        shortcut_name,
                        resolved_dir.display()
                    )
                })?;
                Ok(Box::new(CreateCommit { handle }))
            }
            Shortcut::Delete {
                shortcut_path,
                shortcut_name,
            } => {
                let handle = shortcut::delete(
                    &shortcut_path
                        .resolve()
                        .context("Failed to resolve shortcut path")?,
                    shortcut_name,
                )
                .context("Failed to prepare shortcut deletion")?;
                Ok(Box::new(DeleteCommit { handle }))
            }
        }
    }
}

#[derive(Debug)]
enum InverseCommit {
    Delete { path: PathBuf },
    None,
}

#[async_trait]
impl TaskInverseCommit for InverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            InverseCommit::Delete { path } => {
                if path.exists() {
                    tokio::fs::remove_file(&path).await.with_context(|| {
                        format!("Failed to delete shortcut at {}", path.display())
                    })?;
                }
            }
            InverseCommit::None => {}
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for Shortcut {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            Shortcut::Create {
                shortcut_dir_path,
                shortcut_name,
                ..
            } => {
                let path = shortcut_dir_path
                    .resolve()
                    .context("Failed to resolve shortcut path for inverse operation")?
                    .join(format!("{shortcut_name}.lnk"));

                if path.exists() {
                    Ok(Box::new(InverseCommit::None))
                } else {
                    Ok(Box::new(InverseCommit::Delete { path }))
                }
            }
            Shortcut::Delete { .. } => Ok(Box::new(InverseCommit::None)),
        }
    }
}

impl ShortcutPath {
    fn resolve(&self) -> Option<PathBuf> {
        match self {
            ShortcutPath::Desktop => dirs::desktop_dir(),
            ShortcutPath::StartMenu { scope, id } => Some({
                let system_drive_letter = get_system_drive_letter();
                let username = get_username().ok()?;
                match scope {
                    Scope::CurrentUser => PathBuf::from(format!(
                        r"{system_drive_letter}:\Users\{username}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{id}",
                    )),
                    Scope::AllUsers => PathBuf::from(format!(
                        r"{system_drive_letter}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{id}",
                    )),
                }
            }),
            ShortcutPath::Library => todo!(),
            ShortcutPath::StartUp => todo!(),
            ShortcutPath::Custom(path) => Some(path.clone()),
        }
    }
}
