use appporter_utils::{env::Env, shortcut};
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
struct ShortcutCreateCommit {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl TaskCommit for ShortcutCreateCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        shortcut::create_commit(&self.handle).context("Failed to create shortcut")?;
        Ok(())
    }
}

#[derive(Debug)]
struct ShortcutDeleteCommit {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl TaskCommit for ShortcutDeleteCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        shortcut::delete_commit(self.handle)
            .await
            .context("Failed to delete shortcut")?;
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
                    .await
                    .context("Failed to resolve shortcut path")?;
                println!("Creating shortcut:");
                println!("  dir: {}", resolved_dir.display());
                println!("  name: {}", shortcut_name);
                println!("  icon: {:?}", shortcut_icon_path);
                println!("  target: {}", target_path.display());

                let handle = shortcut::create_prepare(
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
                Ok(Box::new(ShortcutCreateCommit { handle }))
            }
            Shortcut::Delete {
                shortcut_path,
                shortcut_name,
            } => {
                let handle = shortcut::delete_prepare(
                    shortcut_path
                        .resolve()
                        .await
                        .context("Failed to resolve shortcut path")?,
                    shortcut_name,
                )
                .context("Failed to prepare shortcut deletion")?;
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
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            ShortcutInverseCommit::Delete { path } => {
                if path.exists() {
                    tokio::fs::remove_file(&path).await.with_context(|| {
                        format!("Failed to delete shortcut at {}", path.display())
                    })?;
                }
            }
            ShortcutInverseCommit::None => {}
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
                    .await
                    .context("Failed to resolve shortcut path for inverse operation")?
                    .join(format!("{shortcut_name}.lnk"));

                if path.exists() {
                    Ok(Box::new(ShortcutInverseCommit::None))
                } else {
                    Ok(Box::new(ShortcutInverseCommit::Delete { path }))
                }
            }
            Shortcut::Delete { .. } => Ok(Box::new(ShortcutInverseCommit::None)),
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
