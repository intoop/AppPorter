use crate::{
    operation::{
        task::{Handle, HandleList, Task, TaskList},
        transaction::progress::TaskProgressWeight,
    },
    prelude::*,
};
use appporter_utils::windows::path_shim;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "PathShimAdd")]
pub(crate) struct Add {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    target_path: PathBuf,
    is_gui: bool,
}
#[async_trait]
impl Task for Add {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.03,
            prepare: 0.12,
            execute: 0.12,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)?;

        if handle.shim_config_path.exists() {
            let target_path_str = tokio::fs::read_to_string(&handle.shim_config_path).await?;
            Ok(TaskList::PathShimAdd(Self {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
                target_path: PathBuf::from(target_path_str),
                is_gui: false,
            }))
        } else {
            Ok(TaskList::PathShimDelete(Delete {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
            }))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let init_handle = path_shim::init(self.scope, &self.main_library_path)?;

        let add_handle = path_shim::add(
            self.scope,
            &self.main_library_path,
            &self.name,
            &self.target_path,
            self.is_gui,
        )
        .await?;

        Ok(HandleList::PathShimAdd(Box::from(AddHandle {
            init_handle,
            add_handle,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct AddHandle {
    init_handle: Option<path_shim::InitHandle>,
    add_handle: path_shim::AddHandle,
}
#[async_trait]
impl Handle for AddHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(init_handle) = self.init_handle {
            init_handle.commit()?;
        }

        self.add_handle.commit().await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "PathShimDelete")]
pub(crate) struct Delete {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
}
#[async_trait]
impl Task for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.05,
            prepare: 0.03,
            execute: 0.08,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)?;

        if handle.shim_config_path.exists() {
            let target_path_str = tokio::fs::read_to_string(&handle.shim_config_path).await?;
            Ok(TaskList::PathShimAdd(Add {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
                target_path: PathBuf::from(target_path_str),
                is_gui: false,
            }))
        } else {
            Ok(TaskList::Noop(crate::operation::task::NoopTask))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)?;
        Ok(HandleList::PathShimDelete(Box::from(DeleteHandle {
            handle,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    handle: path_shim::DeleteHandle,
}
#[async_trait]
impl Handle for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().await?;
        Ok(())
    }
}
