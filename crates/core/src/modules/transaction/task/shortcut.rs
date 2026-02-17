use async_trait::async_trait;
use utils::{
    shortcut,
    system_info::{get_system_drive_letter, get_username},
};

use super::{
    Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollback,
};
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

#[async_trait]
impl TaskRollback<Forward> for Shortcut<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Shortcut::Create(task) => task.get_rollback_task().await,
            Shortcut::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Inverse> for Shortcut<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Shortcut::Create(task) => task.get_rollback_task().await,
            Shortcut::Delete(task) => task.get_rollback_task().await,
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
pub struct Create<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    existed_before: Option<bool>,
}

#[async_trait]
impl TaskRollback<Forward> for Create<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let path = self
            .shortcut_dir_path
            .resolve()
            .context("Failed to resolve shortcut path for inverse operation")?
            .join(format!("{}.lnk", self.shortcut_name));
        let existed_before = path.exists();

        Ok(super::Task::Shortcut(Shortcut::Create(Create {
            task_mode: std::marker::PhantomData,
            shortcut_dir_path: self.shortcut_dir_path.clone(),
            shortcut_name: self.shortcut_name.clone(),
            shortcut_icon_path: None,
            target_path: PathBuf::default(),
            existed_before: Some(existed_before),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for Create<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let resolved_dir = self
            .shortcut_dir_path
            .resolve()
            .context("Failed to resolve shortcut path")?;

        let handle = shortcut::create(
            &resolved_dir,
            &self.shortcut_name,
            self.shortcut_icon_path.as_deref(),
            &self.target_path,
        )
        .with_context(|| {
            format!(
                "Failed to prepare shortcut creation for {} in {}",
                self.shortcut_name,
                resolved_dir.display()
            )
        })?;
        Ok(ForwardHandle::ShortcutCreate(Box::new(
            CreateForwardHandle { handle },
        )))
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

#[async_trait]
impl TaskRollback<Inverse> for Create<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        let existed = self.existed_before.unwrap_or(false);
        if existed {
            Ok(super::Task::Shortcut(Shortcut::Create(Create {
                task_mode: std::marker::PhantomData,
                shortcut_dir_path: self.shortcut_dir_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                shortcut_icon_path: self.shortcut_icon_path.clone(),
                target_path: self.target_path.clone(),
                existed_before: None,
            })))
        } else {
            Ok(super::Task::Shortcut(Shortcut::Delete(Delete {
                task_mode: std::marker::PhantomData,
                shortcut_path: self.shortcut_dir_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                restore_target_path: None,
                restore_icon_path: None,
            })))
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Create<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        if self.existed_before.unwrap_or(false) {
            Ok(InverseHandle::ShortcutCreate(InverseCreateHandle::None))
        } else {
            Ok(InverseHandle::ShortcutCreate(InverseCreateHandle::Delete {
                path: self
                    .shortcut_dir_path
                    .resolve()
                    .context("Failed to resolve shortcut path")?
                    .join(format!("{}.lnk", self.shortcut_name)),
            }))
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Delete<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    shortcut_path: ShortcutPath,
    shortcut_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_target_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_icon_path: Option<String>,
}

#[async_trait]
impl TaskRollback<Forward> for Delete<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let path = self
            .shortcut_path
            .resolve()
            .context("Failed to resolve shortcut path")?
            .join(format!("{}.lnk", self.shortcut_name));

        let restore_target_path = if path.exists() {
            Some(PathBuf::new())
        } else {
            None
        };

        Ok(super::Task::Shortcut(Shortcut::Delete(Delete {
            task_mode: std::marker::PhantomData,
            shortcut_path: self.shortcut_path.clone(),
            shortcut_name: self.shortcut_name.clone(),
            restore_target_path,
            restore_icon_path: None,
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for Delete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = shortcut::delete(
            &self
                .shortcut_path
                .resolve()
                .context("Failed to resolve shortcut path")?,
            &self.shortcut_name,
        )
        .context("Failed to prepare shortcut deletion")?;
        Ok(ForwardHandle::ShortcutDelete(DeleteForwardHandle {
            handle,
        }))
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
impl TaskRollback<Inverse> for Delete<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        if self.restore_target_path.is_some() {
            Ok(super::Task::Shortcut(Shortcut::Create(Create {
                task_mode: std::marker::PhantomData,
                shortcut_dir_path: self.shortcut_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                shortcut_icon_path: self.restore_icon_path.clone(),
                target_path: self.restore_target_path.clone().unwrap_or_default(),
                existed_before: None,
            })))
        } else {
            Ok(super::Task::Shortcut(Shortcut::Delete(Delete {
                task_mode: std::marker::PhantomData,
                shortcut_path: self.shortcut_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                restore_target_path: None,
                restore_icon_path: None,
            })))
        }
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
