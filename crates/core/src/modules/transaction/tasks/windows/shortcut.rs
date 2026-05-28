use utils::windows::shortcut;

use crate::{
    prelude::*,
    transaction::{
        progress::TaskProgressWeight,
        tasks::{Handle, HandleList, Task, TaskList},
    },
};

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
pub(crate) struct Create {
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
}

#[async_trait]
impl Task for Create {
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

        Ok(TaskList::ShortcutCreateInverse(CreateInverse {
            shortcut_dir_path: self.shortcut_dir_path,
            shortcut_name: self.shortcut_name,
            existed_before,
        }))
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
        Ok(HandleList::ShortcutCreate(Box::from(CreateHandle {
            handle,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CreateInverse {
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    existed_before: bool,
}

#[async_trait]
impl Task for CreateInverse {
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
            Ok(HandleList::ShortcutCreateInverse(Box::from(
                CreateInverseHandle::None,
            )))
        } else {
            Ok(HandleList::ShortcutCreateInverse(Box::from(
                CreateInverseHandle::Delete {
                    path: self
                        .shortcut_dir_path
                        .resolve()
                        .context("Failed to resolve shortcut path")?
                        .join(format!("{}.lnk", self.shortcut_name)),
                },
            )))
        }
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl Handle for CreateHandle {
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
pub(crate) struct Delete {
    shortcut_path: ShortcutPath,
    shortcut_name: String,
}

#[async_trait]
impl Task for Delete {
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

        Ok(TaskList::ShortcutDeleteInverse(DeleteInverse {
            shortcut_path: self.shortcut_path,
            shortcut_name: self.shortcut_name,
            restore_target_path,
            restore_icon_path: None,
        }))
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
        Ok(HandleList::ShortcutDelete(Box::from(DeleteHandle {
            handle,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct DeleteInverse {
    shortcut_path: ShortcutPath,
    shortcut_name: String,
    restore_target_path: Option<PathBuf>,
    restore_icon_path: Option<String>,
}

#[async_trait]
impl Task for DeleteInverse {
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
        Ok(HandleList::ShortcutDeleteInverse(Box::from(
            DeleteInverseHandle {
                shortcut_path: self.shortcut_path,
                shortcut_name: self.shortcut_name,
                restore_target_path: self.restore_target_path,
                restore_icon_path: self.restore_icon_path,
            },
        )))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl Handle for DeleteHandle {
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
