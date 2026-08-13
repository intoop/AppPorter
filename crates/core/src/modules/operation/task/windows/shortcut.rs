use crate::{
    operation::{
        task::{
            Handle, HandleKind, Kind, Task,
            windows::{dir, file},
        },
        transaction::progress::TaskProgressWeight,
    },
    prelude::*,
};
use appporter_utils::windows::shortcut;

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
            Self::Desktop => dirs::desktop_dir(),
            Self::StartMenu { scope, id } => start_menu_base_path(*scope)
                .map(|path| path.join("AppPorter-Library").join(id.to_string())),
            Self::StartUp { scope, id } => start_menu_base_path(*scope).map(|path| {
                path.join("Startup")
                    .join("AppPorter-Library")
                    .join(id.to_string())
            }),
            Self::Custom(path) => Some(path.clone()),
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
impl Kind for Create {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.05,
            execute: 0.08,
        }
    }

    async fn get_rollback_task(self) -> Result<Task> {
        let path = self
            .shortcut_dir_path
            .resolve()
            .ok_code(Error::ShortcutPathUnavailable)?
            .join(format!("{}.lnk", self.shortcut_name));

        if path.exists() {
            let backup = dir::take_backup(&path)?;
            Ok(Task::FileCopy(file::Copy {
                from: backup,
                to: path,
            }))
        } else {
            Ok(Task::ShortcutDelete(Delete {
                shortcut_path: self.shortcut_dir_path,
                shortcut_name: self.shortcut_name,
            }))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let resolved_dir = self
            .shortcut_dir_path
            .resolve()
            .ok_code(Error::ShortcutPathUnavailable)?;

        let handle = shortcut::create(
            &resolved_dir,
            &self.shortcut_name,
            self.shortcut_icon_path.as_deref(),
            &self.target_path,
        )?;
        Ok(Handle::ShortcutCreate(Box::from(CreateHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    handle: shortcut::ShortcutHandle,
}
#[async_trait]
impl HandleKind for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit()?;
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
impl Kind for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.03,
            execute: 0.04,
        }
    }

    async fn get_rollback_task(self) -> Result<Task> {
        let path = self
            .shortcut_path
            .resolve()
            .ok_code(Error::ShortcutPathUnavailable)?
            .join(format!("{}.lnk", self.shortcut_name));

        if path.exists() {
            let backup = dir::take_backup(&path)?;
            Ok(Task::FileCopy(file::Copy {
                from: backup,
                to: path,
            }))
        } else {
            Ok(Task::Noop(crate::operation::task::NoopTask))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let handle = shortcut::delete(
            &self
                .shortcut_path
                .resolve()
                .ok_code(Error::ShortcutPathUnavailable)?,
            &self.shortcut_name,
        )?;
        Ok(Handle::ShortcutDelete(Box::from(DeleteHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            h.commit().await?;
        }
        Ok(())
    }
}
