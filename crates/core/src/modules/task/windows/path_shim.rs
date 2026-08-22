use crate::{
    instance::ExecutableType,
    prelude::*,
    task::{Handle, HandleKind, Kind, Task},
    transaction::progress::TaskProgressWeight,
};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

const SHIM_CLI_BIN: &[u8] = include_bytes!("../../../../resources/appporter-shim-cli.exe");
const SHIM_GUI_BIN: &[u8] = include_bytes!("../../../../resources/appporter-shim-gui.exe");

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "PathShimAdd")]
pub(crate) struct Add {
    pub(crate) scope: Scope,
    pub(crate) main_library_path: PathBuf,
    pub(crate) name: String,
    pub(crate) target_path: PathBuf,
    pub(crate) executable_type: ExecutableType,
}
#[async_trait]
impl Kind for Add {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.03,
            prepare: 0.12,
            execute: 0.12,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        let path_shim_path = self.main_library_path.join("path_shim");
        let path_shim_path = match self.scope {
            Scope::CurrentUser => path_shim_path.join("user"),
            Scope::AllUsers => path_shim_path.join("system"),
        };
        let shim_config_path = path_shim_path
            .join("config")
            .join(format!("{}.shim", self.name));

        if shim_config_path.exists() {
            let target_path_str = tokio::fs::read_to_string(&shim_config_path).await?;
            Ok(Some(Task::PathShimAdd(Self {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
                target_path: PathBuf::from(target_path_str),
                executable_type: ExecutableType::Cli,
            })))
        } else {
            Ok(Some(Task::PathShimDelete(Delete {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
            })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let path_shim_path = self.main_library_path.join("path_shim");
        let path_shim_path = match self.scope {
            Scope::CurrentUser => path_shim_path.join("user"),
            Scope::AllUsers => path_shim_path.join("system"),
        };

        let path_name = match self.scope {
            Scope::CurrentUser => "Path",
            Scope::AllUsers => "path",
        };

        let current_path = {
            let key = match self.scope {
                Scope::CurrentUser => CURRENT_USER.create("Environment").code(Error::Unknown)?,
                Scope::AllUsers => LOCAL_MACHINE
                    .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                    .code(Error::Unknown)?,
            };
            key.get_string(path_name).code(Error::Unknown)?
        };

        let mut current_path_vec = current_path.split(';').collect::<Vec<_>>();
        let path_shim_path_str = path_shim_path.to_string_lossy();

        let init_handle = if current_path_vec
            .iter()
            .any(|entry| entry.eq_ignore_ascii_case(path_shim_path_str.as_ref()))
        {
            None
        } else {
            current_path_vec.push(path_shim_path_str.as_ref());
            let new_path = current_path_vec.join(";");
            Some(InitHandle {
                scope: self.scope,
                path_name,
                new_path,
            })
        };

        let shim_bytes = match self.executable_type {
            ExecutableType::Gui => SHIM_GUI_BIN,
            ExecutableType::Cli => SHIM_CLI_BIN,
        };

        let path_shim_config_path = path_shim_path.join("config");
        tokio::fs::create_dir_all(&path_shim_config_path).await?;

        let bin_path = path_shim_path.join(format!("{}.exe", self.name));
        let shim_config_path = path_shim_config_path.join(format!("{}.shim", self.name));

        Ok(Handle::PathShimAdd(Box::from(AddHandle {
            init_handle,
            bin_path,
            shim_bytes,
            shim_config_path,
            target_path_str: self.target_path.to_string_lossy().into_owned(),
        })))
    }
}

#[derive(Debug)]
pub(crate) struct InitHandle {
    scope: Scope,
    path_name: &'static str,
    new_path: String,
}

#[derive(Debug)]
pub(crate) struct AddHandle {
    init_handle: Option<InitHandle>,
    bin_path: PathBuf,
    shim_bytes: &'static [u8],
    shim_config_path: PathBuf,
    target_path_str: String,
}
#[async_trait]
impl HandleKind for AddHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(init_handle) = self.init_handle {
            let key = match init_handle.scope {
                Scope::CurrentUser => CURRENT_USER.create("Environment").code(Error::Unknown)?,
                Scope::AllUsers => LOCAL_MACHINE
                    .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                    .code(Error::Unknown)?,
            };
            key.set_expand_string(init_handle.path_name, &init_handle.new_path)
                .code(Error::Unknown)?;
        }

        tokio::fs::write(&self.bin_path, self.shim_bytes).await?;
        tokio::fs::write(&self.shim_config_path, self.target_path_str.as_bytes()).await?;

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "PathShimDelete")]
pub(crate) struct Delete {
    pub(crate) scope: Scope,
    pub(crate) main_library_path: PathBuf,
    pub(crate) name: String,
}
#[async_trait]
impl Kind for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.05,
            prepare: 0.03,
            execute: 0.08,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        let path_shim_path = self.main_library_path.join("path_shim");
        let path_shim_path = match self.scope {
            Scope::CurrentUser => path_shim_path.join("user"),
            Scope::AllUsers => path_shim_path.join("system"),
        };
        let shim_config_path = path_shim_path
            .join("config")
            .join(format!("{}.shim", self.name));

        if shim_config_path.exists() {
            let target_path_str = tokio::fs::read_to_string(&shim_config_path).await?;
            Ok(Some(Task::PathShimAdd(Add {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
                target_path: PathBuf::from(target_path_str),
                executable_type: ExecutableType::Cli,
            })))
        } else {
            Ok(None)
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let path_shim_path = self.main_library_path.join("path_shim");
        let path_shim_path = match self.scope {
            Scope::CurrentUser => path_shim_path.join("user"),
            Scope::AllUsers => path_shim_path.join("system"),
        };

        let bin_path = path_shim_path.join(format!("{}.exe", self.name));
        let shim_config_path = path_shim_path
            .join("config")
            .join(format!("{}.shim", self.name));

        Ok(Handle::PathShimDelete(Box::from(DeleteHandle {
            bin_path,
            shim_config_path,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    bin_path: PathBuf,
    shim_config_path: PathBuf,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.bin_path.exists() {
            tokio::fs::remove_file(&self.bin_path).await?;
        }

        if self.shim_config_path.exists() {
            tokio::fs::remove_file(&self.shim_config_path).await?;
        }

        Ok(())
    }
}
