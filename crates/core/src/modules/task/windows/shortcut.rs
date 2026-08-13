use crate::{
    prelude::*,
    task::{
        Handle, HandleKind, Kind, Task,
        windows::fs::{self, dir},
    },
    transaction::progress::TaskProgressWeight,
};
use mslnk::ShellLink;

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
            Ok(Task::FsFileCopy(fs::file::Copy {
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

        let mut shell_link = ShellLink::default();

        let parent = self
            .target_path
            .parent()
            .ok_code(Error::ParentDirectoryUnavailable)?;
        let parent_str = parent.to_str().ok_code(Error::InvalidUtf8Path)?;
        shell_link.set_working_dir(Some(parent_str.to_owned()));
        let file_name = self
            .target_path
            .file_name()
            .ok_code(Error::FileNameUnavailable)?;
        let file_name_str = file_name.to_str().ok_code(Error::InvalidUtf8Path)?;
        shell_link.set_relative_path(Some(format!("./{file_name_str}")));

        if let Some(shortcut_icon_path) = self.shortcut_icon_path.as_deref() {
            shell_link.set_icon_location(Some(shortcut_icon_path.to_owned()));
        }

        std::fs::create_dir_all(&resolved_dir)?;

        let shortcut_path = resolved_dir.join(format!("{}.lnk", self.shortcut_name));

        Ok(Handle::ShortcutCreate(Box::from(CreateHandle {
            shell_link,
            shortcut_path,
        })))
    }
}

pub(crate) struct CreateHandle {
    shell_link: ShellLink,
    shortcut_path: PathBuf,
}

impl std::fmt::Debug for CreateHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateHandle")
            .field("shortcut_path", &self.shortcut_path)
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl HandleKind for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.shell_link
            .create_lnk(self.shortcut_path.display().to_string())?;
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
            Ok(Task::FsFileCopy(fs::file::Copy {
                from: backup,
                to: path,
            }))
        } else {
            Ok(Task::Noop(crate::task::NoopTask))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let shortcut_dir_path = self
            .shortcut_path
            .resolve()
            .ok_code(Error::ShortcutPathUnavailable)?;
        let shortcut_path = shortcut_dir_path.join(format!("{}.lnk", self.shortcut_name));
        let shortcut_path = shortcut_path.exists().then_some(shortcut_path);
        Ok(Handle::ShortcutDelete(Box::from(DeleteHandle {
            shortcut_path,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    shortcut_path: Option<PathBuf>,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(shortcut_path) = self.shortcut_path {
            tokio::fs::remove_file(&shortcut_path).await?;
        }
        Ok(())
    }
}
