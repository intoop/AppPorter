use async_trait::async_trait;
use utils::{
    shortcut,
    system_info::{get_system_drive_letter, get_username},
};

use super::{Forward, Inverse, ForwardHandle, InverseHandle, TaskCommit, TaskPrepare};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Shortcut<M: TaskMode> {
    #[serde(rename = "shortcut.create")]
    Create(Create<M>),
    #[serde(rename = "shortcut.delete")]
    Delete(Delete<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for Shortcut<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Shortcut::Create(task) => task.prepare().await,
            Shortcut::Delete(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Shortcut<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Shortcut::Create(task) => task.prepare().await,
            Shortcut::Delete(task) => task.prepare().await,
        }
    }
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Create<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
}

#[async_trait]
impl TaskPrepare<Forward> for Create<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Create {
                task_mode: _,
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
                Ok(ForwardHandle::ShortcutCreate(CreateForwardHandle { handle }))
            }
        }
    }
}

#[derive(Debug)]
pub struct CreateForwardHandle {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl TaskCommit<Forward> for CreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().context("Failed to create shortcut")?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Delete<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    shortcut_path: ShortcutPath,
    shortcut_name: String,
}

#[async_trait]
impl TaskPrepare<Forward> for Delete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Delete {
                task_mode: _,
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
                Ok(ForwardHandle::ShortcutDelete(DeleteForwardHandle { handle }))
            }
        }
    }
}

#[derive(Debug)]
pub struct DeleteForwardHandle {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl TaskCommit<Forward> for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            h.commit().await.context("Failed to delete shortcut")?;
        }
        Ok(())
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Create<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Create {
                task_mode: _,
                shortcut_dir_path,
                shortcut_name,
                ..
            } => {
                let path = shortcut_dir_path
                    .resolve()
                    .context("Failed to resolve shortcut path for inverse operation")?
                    .join(format!("{shortcut_name}.lnk"));

                if path.exists() {
                    Ok(InverseHandle::ShortcutCreate(InverseCreateHandle::None))
                } else {
                    Ok(InverseHandle::ShortcutCreate(InverseCreateHandle::Delete { path }))
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum InverseCreateHandle {
    Delete { path: PathBuf },
    None,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseCreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            InverseCreateHandle::Delete { path } => {
                if path.exists() {
                    tokio::fs::remove_file(&path).await.with_context(|| {
                        format!("Failed to delete shortcut at {}", path.display())
                    })?;
                }
            }
            InverseCreateHandle::None => {}
        }
        Ok(())
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Delete<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        Ok(InverseHandle::ShortcutDelete(InverseDeleteHandle {}))
    }
}

#[derive(Debug)]
pub struct InverseDeleteHandle {}

#[async_trait]
impl TaskCommit<Inverse> for InverseDeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}
