use utils::windows::shortcut;

use crate::{
    operation::{
        task::{Handle, HandleList, Task, TaskList},
        transaction::progress::TaskProgressWeight,
    },
    prelude::*,
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ShortcutPath {
    Desktop,
    StartMenu { scope: Scope, id: Uuid },
    StartUp { scope: Scope, id: Uuid },
    Custom(PathBuf),
}

impl ShortcutPath {
    fn resolve(&self) -> Option<PathBuf> {
        match self {
            ShortcutPath::Desktop => dirs::desktop_dir(),
            ShortcutPath::StartMenu { scope, id } => start_menu_base_path(*scope)
                .map(|path| path.join("AppPorter-Library").join(id.to_string())),
            ShortcutPath::StartUp { scope, id } => start_menu_base_path(*scope).map(|path| {
                path.join("Startup")
                    .join("AppPorter-Library")
                    .join(id.to_string())
            }),
            ShortcutPath::Custom(path) => Some(path.clone()),
        }
    }
}

fn start_menu_base_path(scope: Scope) -> Option<PathBuf> {
    let env_var = match scope {
        Scope::CurrentUser => "APPDATA",
        Scope::AllUsers => "ProgramData",
    };

    std::env::var_os(env_var)
        .map(PathBuf::from)
        .map(|path| path.join(r"Microsoft\Windows\Start Menu\Programs"))
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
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
            .ok_code(CoreError::ShortcutPathUnavailable)?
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
            .ok_code(CoreError::ShortcutPathUnavailable)?;

        let handle = shortcut::create(
            &resolved_dir,
            &self.shortcut_name,
            self.shortcut_icon_path.as_deref(),
            &self.target_path,
        )?;
        Ok(HandleList::ShortcutCreate(Box::from(CreateHandle {
            handle,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    handle: shortcut::ShortcutHandle,
}
#[async_trait]
impl Handle for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit()?;
        Ok(())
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
        Ok(TaskList::Noop(crate::operation::task::NoopTask))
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
                        .ok_code(CoreError::ShortcutPathUnavailable)?
                        .join(format!("{}.lnk", self.shortcut_name)),
                },
            )))
        }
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
                    tokio::fs::remove_file(&path).await?;
                }
            }
            CreateInverseHandle::None => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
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
            .ok_code(CoreError::ShortcutPathUnavailable)?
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
                .ok_code(CoreError::ShortcutPathUnavailable)?,
            &self.shortcut_name,
        )?;
        Ok(HandleList::ShortcutDelete(Box::from(DeleteHandle {
            handle,
        })))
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
            h.commit().await?;
        }
        Ok(())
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
        Ok(TaskList::Noop(crate::operation::task::NoopTask))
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
                .ok_code(CoreError::ShortcutPathUnavailable)?;
            let handle = shortcut::create(
                &resolved_dir,
                &self.shortcut_name,
                self.restore_icon_path.as_deref(),
                &target_path,
            )?;
            handle.commit()?;
        }
        Ok(())
    }
}
