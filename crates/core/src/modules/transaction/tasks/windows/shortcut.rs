use utils::windows::{
    shortcut,
    system_info::{get_system_drive_letter, get_username},
};

use crate::{
    prelude::*,
    transaction::tasks::{
        Handle, HandleList, Task, TaskDirection, TaskList, impl_handle_category, impl_task_category,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Shortcut {
    #[serde(rename = "shortcut.create")]
    Create(ShortcutCreate),
    #[serde(rename = "shortcut.delete")]
    Delete(ShortcutDelete),
}
impl_task_category!(Shortcut { Create, Delete });

#[derive(Debug)]
pub(crate) enum ShortcutHandle {
    CreateForward(Box<CreateForwardHandle>),
    CreateInverse(Box<CreateInverseHandle>),
    DeleteForward(Box<DeleteForwardHandle>),
    DeleteInverse(Box<DeleteInverseHandle>),
}
impl_handle_category!(ShortcutHandle {
    CreateForward,
    CreateInverse,
    DeleteForward,
    DeleteInverse
});

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ShortcutPath {
    Desktop,
    StartMenu { scope: Scope, id: String },
    Library,
    StartUp { scope: Scope, id: String },
    Custom(PathBuf),
}

impl ShortcutPath {
    fn resolve(&self) -> Option<PathBuf> {
        match self {
            ShortcutPath::Desktop => dirs::desktop_dir(),
            ShortcutPath::StartMenu { scope, id } => Some({
                match scope {
                    Scope::CurrentUser => PathBuf::from(format!(
                        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{id}",
                    )),
                    Scope::AllUsers => PathBuf::from(format!(
                        r"%ProgramData%\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{id}",
                    )),
                }
            }),
            ShortcutPath::Library => todo!(),
            ShortcutPath::StartUp { scope, id } => Some({
                match scope {
                    Scope::CurrentUser => PathBuf::from(format!(
                        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\AppPorter-Library\{id}",
                    )),
                    Scope::AllUsers => PathBuf::from(format!(
                        r"%ProgramData%\Microsoft\Windows\Start Menu\Programs\Startup\AppPorter-Library\{id}",
                    )),
                }
            }),
            ShortcutPath::Custom(path) => Some(path.clone()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShortcutCreate {
    #[serde(skip)]
    direction: TaskDirection,
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    existed_before: Option<bool>,
}

#[async_trait]
impl Task for ShortcutCreate {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        match self.direction {
            TaskDirection::Forward => {
                let path = self
                    .shortcut_dir_path
                    .resolve()
                    .context("Failed to resolve shortcut path for inverse operation")?
                    .join(format!("{}.lnk", self.shortcut_name));
                let existed_before = path.exists();

                Ok(TaskList::Shortcut(Shortcut::Create(ShortcutCreate {
                    direction: TaskDirection::Inverse,
                    shortcut_dir_path: self.shortcut_dir_path,
                    shortcut_name: self.shortcut_name,
                    shortcut_icon_path: None,
                    target_path: PathBuf::default(),
                    existed_before: Some(existed_before),
                })))
            }
            TaskDirection::Inverse => {
                let existed = self.existed_before.unwrap_or(false);
                if existed {
                    Ok(TaskList::Shortcut(Shortcut::Create(ShortcutCreate {
                        direction: TaskDirection::Forward,
                        shortcut_dir_path: self.shortcut_dir_path,
                        shortcut_name: self.shortcut_name,
                        shortcut_icon_path: self.shortcut_icon_path,
                        target_path: self.target_path,
                        existed_before: None,
                    })))
                } else {
                    Ok(TaskList::Shortcut(Shortcut::Delete(ShortcutDelete {
                        direction: TaskDirection::Forward,
                        shortcut_path: self.shortcut_dir_path,
                        shortcut_name: self.shortcut_name,
                        restore_target_path: None,
                        restore_icon_path: None,
                    })))
                }
            }
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        match self.direction {
            TaskDirection::Forward => {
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
                Ok(HandleList::Shortcut(ShortcutHandle::CreateForward(
                    Box::from(CreateForwardHandle { handle }),
                )))
            }
            TaskDirection::Inverse => {
                if self.existed_before.unwrap_or(false) {
                    Ok(HandleList::Shortcut(ShortcutHandle::CreateInverse(
                        Box::from(CreateInverseHandle::None),
                    )))
                } else {
                    Ok(HandleList::Shortcut(ShortcutHandle::CreateInverse(
                        Box::from(CreateInverseHandle::Delete {
                            path: self
                                .shortcut_dir_path
                                .resolve()
                                .context("Failed to resolve shortcut path")?
                                .join(format!("{}.lnk", self.shortcut_name)),
                        }),
                    )))
                }
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct CreateForwardHandle {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl Handle for CreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().context("Failed to create shortcut")?;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) enum CreateInverseHandle {
    Delete { path: PathBuf },
    None,
}

#[async_trait]
impl Handle for CreateInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            CreateInverseHandle::Delete { path } => {
                if path.exists() {
                    tokio::fs::remove_file(&path).await.with_context(|| {
                        format!("Failed to delete shortcut at {}", path.display())
                    })?;
                }
            }
            CreateInverseHandle::None => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShortcutDelete {
    #[serde(skip)]
    direction: TaskDirection,
    shortcut_path: ShortcutPath,
    shortcut_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    restore_target_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    restore_icon_path: Option<String>,
}

#[async_trait]
impl Task for ShortcutDelete {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        match self.direction {
            TaskDirection::Forward => {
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

                Ok(TaskList::Shortcut(Shortcut::Delete(ShortcutDelete {
                    direction: TaskDirection::Inverse,
                    shortcut_path: self.shortcut_path,
                    shortcut_name: self.shortcut_name,
                    restore_target_path,
                    restore_icon_path: None,
                })))
            }
            TaskDirection::Inverse => {
                if self.restore_target_path.is_some() {
                    Ok(TaskList::Shortcut(Shortcut::Create(ShortcutCreate {
                        direction: TaskDirection::Forward,
                        shortcut_dir_path: self.shortcut_path,
                        shortcut_name: self.shortcut_name,
                        shortcut_icon_path: self.restore_icon_path,
                        target_path: self.restore_target_path.unwrap_or_default(),
                        existed_before: None,
                    })))
                } else {
                    Ok(TaskList::Shortcut(Shortcut::Delete(ShortcutDelete {
                        direction: TaskDirection::Forward,
                        shortcut_path: self.shortcut_path,
                        shortcut_name: self.shortcut_name,
                        restore_target_path: None,
                        restore_icon_path: None,
                    })))
                }
            }
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        match self.direction {
            TaskDirection::Forward => {
                let handle = shortcut::delete(
                    &self
                        .shortcut_path
                        .resolve()
                        .context("Failed to resolve shortcut path")?,
                    &self.shortcut_name,
                )
                .context("Failed to prepare shortcut deletion")?;
                Ok(HandleList::Shortcut(ShortcutHandle::DeleteForward(
                    Box::from(DeleteForwardHandle { handle }),
                )))
            }
            TaskDirection::Inverse => Ok(HandleList::Shortcut(ShortcutHandle::DeleteInverse(
                Box::from(DeleteInverseHandle {}),
            ))),
        }
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl Handle for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            h.commit().await.context("Failed to delete shortcut")?;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct DeleteInverseHandle {}

#[async_trait]
impl Handle for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}
