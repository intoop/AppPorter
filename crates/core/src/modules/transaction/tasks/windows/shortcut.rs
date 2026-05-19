use utils::windows::shortcut;

use crate::{
    prelude::*,
    transaction::{
        progress::TaskProgressWeight,
        tasks::{Handle, HandleList, Task, TaskList, impl_handle_category, impl_task_category},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Shortcut {
    #[serde(rename = "shortcut.create")]
    CreateForward(ShortcutCreateForward),
    #[serde(skip)]
    CreateInverse(ShortcutCreateInverse),
    #[serde(rename = "shortcut.delete")]
    DeleteForward(ShortcutDeleteForward),
    #[serde(skip)]
    DeleteInverse(ShortcutDeleteInverse),
}
impl_task_category!(Shortcut {
    CreateForward,
    CreateInverse,
    DeleteForward,
    DeleteInverse
});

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
#[serde(rename = "ShortcutCreate")]
pub(crate) struct ShortcutCreateForward {
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
}

#[async_trait]
impl Task for ShortcutCreateForward {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.05,
            execute: 0.08,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        let path = self
            .shortcut_dir_path
            .resolve()
            .context("Failed to resolve shortcut path for inverse operation")?
            .join(format!("{}.lnk", self.shortcut_name));
        let existed_before = path.exists();

        Ok(TaskList::Shortcut(Shortcut::CreateInverse(
            ShortcutCreateInverse {
                shortcut_dir_path: self.shortcut_dir_path,
                shortcut_name: self.shortcut_name,
                existed_before,
            },
        )))
    }

    async fn prepare(self) -> Result<HandleList> {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShortcutCreateInverse {
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    existed_before: bool,
}

#[async_trait]
impl Task for ShortcutCreateInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.02,
            execute: if self.existed_before { 0.01 } else { 0.03 },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        if self.existed_before {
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
#[serde(rename = "ShortcutDelete")]
pub(crate) struct ShortcutDeleteForward {
    shortcut_path: ShortcutPath,
    shortcut_name: String,
}

#[async_trait]
impl Task for ShortcutDeleteForward {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.03,
            execute: 0.04,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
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

        Ok(TaskList::Shortcut(Shortcut::DeleteInverse(
            ShortcutDeleteInverse {
                shortcut_path: self.shortcut_path,
                shortcut_name: self.shortcut_name,
                restore_target_path,
                restore_icon_path: None,
            },
        )))
    }

    async fn prepare(self) -> Result<HandleList> {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShortcutDeleteInverse {
    shortcut_path: ShortcutPath,
    shortcut_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    restore_target_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    restore_icon_path: Option<String>,
}

#[async_trait]
impl Task for ShortcutDeleteInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.01,
            execute: if self.restore_target_path.is_some() {
                0.08
            } else {
                0.01
            },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::Shortcut(ShortcutHandle::DeleteInverse(
            Box::from(DeleteInverseHandle {
                shortcut_path: self.shortcut_path,
                shortcut_name: self.shortcut_name,
                restore_target_path: self.restore_target_path,
                restore_icon_path: self.restore_icon_path,
            }),
        )))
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
pub(crate) struct DeleteInverseHandle {
    shortcut_path: ShortcutPath,
    shortcut_name: String,
    restore_target_path: Option<PathBuf>,
    restore_icon_path: Option<String>,
}

#[async_trait]
impl Handle for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(target_path) = self.restore_target_path {
            let resolved_dir = self
                .shortcut_path
                .resolve()
                .context("Failed to resolve shortcut path")?;
            let handle = shortcut::create(
                &resolved_dir,
                &self.shortcut_name,
                self.restore_icon_path.as_deref(),
                &target_path,
            )
            .context("Failed to prepare shortcut restore")?;
            handle.commit().context("Failed to restore shortcut")?;
        }
        Ok(())
    }
}
