use utils::windows::path_shim;

use crate::{
    prelude::*,
    transaction::{
        progress::TaskProgressWeight,
        tasks::{Handle, HandleList, Task, TaskList},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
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
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to check path shim state")?;
        let existed_before = handle.bin_path.exists();
        Ok(TaskList::PathShimAddInverse(AddInverse {
            scope: self.scope,
            main_library_path: self.main_library_path,
            name: self.name,
            existed_before,
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let init_handle = path_shim::init(self.scope, &self.main_library_path)
            .context("Failed to add to path shim")?;

        let add_handle = path_shim::add(
            self.scope,
            &self.main_library_path,
            &self.name,
            &self.target_path,
            self.is_gui,
        )
        .await
        .context("Failed to add to path shim")?;

        Ok(HandleList::PathShimAdd(Box::from(AddHandle {
            init_handle,
            add_handle,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct AddInverse {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    existed_before: bool,
}

#[async_trait]
impl Task for AddInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.01,
            execute: if self.existed_before { 0.01 } else { 0.08 },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        if self.existed_before {
            Ok(HandleList::PathShimAddInverse(Box::from(
                AddInverseHandle::None,
            )))
        } else {
            Ok(HandleList::PathShimAddInverse(Box::from(
                AddInverseHandle::Delete {
                    scope: self.scope,
                    main_library_path: self.main_library_path,
                    name: self.name,
                },
            )))
        }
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
            init_handle.commit().context("Failed to add to path shim")?;
        }

        self.add_handle
            .commit()
            .await
            .context("Failed to add to path shim")?;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) enum AddInverseHandle {
    Delete {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
    },
    None,
}

#[async_trait]
impl Handle for AddInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            AddInverseHandle::Delete {
                scope,
                main_library_path,
                name,
            } => {
                let handle = path_shim::delete(scope, &main_library_path, &name)
                    .context("Failed to add to path shim")?;
                handle
                    .commit()
                    .await
                    .context("Failed to add to path shim")?;
            }
            AddInverseHandle::None => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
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
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to check path shim state")?;

        let restore_info = if handle.shim_config_path.exists() {
            let target_path_str = tokio::fs::read_to_string(&handle.shim_config_path)
                .await
                .context("Invalid path")?;
            Some((target_path_str, false))
        } else {
            None
        };

        Ok(TaskList::PathShimDeleteInverse(DeleteInverse {
            scope: self.scope,
            main_library_path: self.main_library_path,
            name: self.name,
            restore_info,
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to add to path shim")?;
        Ok(HandleList::PathShimDelete(Box::from(DeleteHandle {
            handle,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct DeleteInverse {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    restore_info: Option<(String, bool)>,
}

#[async_trait]
impl Task for DeleteInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.01,
            execute: if self.restore_info.is_some() {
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
        if let Some((target_path_str, is_gui)) = self.restore_info {
            Ok(HandleList::PathShimDeleteInverse(Box::from(
                DeleteInverseHandle::Restore {
                    scope: self.scope,
                    main_library_path: self.main_library_path,
                    name: self.name,
                    target_path: PathBuf::from(target_path_str),
                    is_gui,
                },
            )))
        } else {
            Ok(HandleList::PathShimDeleteInverse(Box::from(
                DeleteInverseHandle::None,
            )))
        }
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    handle: path_shim::DeleteHandle,
}

#[async_trait]
impl Handle for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to add to path shim")?;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) enum DeleteInverseHandle {
    Restore {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
        target_path: PathBuf,
        is_gui: bool,
    },
    None,
}

#[async_trait]
impl Handle for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            DeleteInverseHandle::Restore {
                scope,
                main_library_path,
                name,
                target_path,
                is_gui,
            } => {
                let handle = path_shim::add(scope, &main_library_path, &name, &target_path, is_gui)
                    .await
                    .context("Failed to add to path shim")?;
                handle
                    .commit()
                    .await
                    .context("Failed to add to path shim")?;
            }
            DeleteInverseHandle::None => {}
        }
        Ok(())
    }
}
