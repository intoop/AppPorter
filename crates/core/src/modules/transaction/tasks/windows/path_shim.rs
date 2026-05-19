use path_shim::{AddHandle, DeleteHandle, InitHandle};
use utils::windows::path_shim;

use crate::{
    prelude::*,
    transaction::{
        progress::TaskProgressWeight,
        tasks::{Handle, HandleList, Task, TaskList, impl_handle_category, impl_task_category},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PathShim {
    #[serde(rename = "pathShim.add")]
    AddForward(PathShimAddForward),
    #[serde(skip)]
    AddInverse(PathShimAddInverse),
    #[serde(rename = "pathShim.delete")]
    DeleteForward(PathShimDeleteForward),
    #[serde(skip)]
    DeleteInverse(PathShimDeleteInverse),
}
impl_task_category!(PathShim {
    AddForward,
    AddInverse,
    DeleteForward,
    DeleteInverse
});

#[derive(Debug)]
pub(crate) enum PathShimHandle {
    AddForward(Box<AddForwardHandle>),
    AddInverse(Box<AddInverseHandle>),
    DeleteForward(Box<DeleteForwardHandle>),
    DeleteInverse(Box<DeleteInverseHandle>),
}
impl_handle_category!(PathShimHandle {
    AddForward,
    AddInverse,
    DeleteForward,
    DeleteInverse
});

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "PathShimAdd")]
pub(crate) struct PathShimAddForward {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    target_path: PathBuf,
    is_gui: bool,
}

#[async_trait]
impl Task for PathShimAddForward {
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
        Ok(TaskList::PathShim(PathShim::AddInverse(
            PathShimAddInverse {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
                existed_before,
            },
        )))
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

        Ok(HandleList::PathShim(PathShimHandle::AddForward(Box::from(
            AddForwardHandle {
                init_handle,
                add_handle,
            },
        ))))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathShimAddInverse {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    existed_before: bool,
}

#[async_trait]
impl Task for PathShimAddInverse {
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
            Ok(HandleList::PathShim(PathShimHandle::AddInverse(Box::from(
                AddInverseHandle::None,
            ))))
        } else {
            Ok(HandleList::PathShim(PathShimHandle::AddInverse(Box::from(
                AddInverseHandle::Delete {
                    scope: self.scope,
                    main_library_path: self.main_library_path,
                    name: self.name,
                },
            ))))
        }
    }
}

#[derive(Debug)]
pub(crate) struct AddForwardHandle {
    init_handle: Option<InitHandle>,
    add_handle: AddHandle,
}

#[async_trait]
impl Handle for AddForwardHandle {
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
pub(crate) struct PathShimDeleteForward {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
}

#[async_trait]
impl Task for PathShimDeleteForward {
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

        Ok(TaskList::PathShim(PathShim::DeleteInverse(
            PathShimDeleteInverse {
                scope: self.scope,
                main_library_path: self.main_library_path,
                name: self.name,
                restore_info,
            },
        )))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to add to path shim")?;
        Ok(HandleList::PathShim(PathShimHandle::DeleteForward(
            Box::from(DeleteForwardHandle { handle }),
        )))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathShimDeleteInverse {
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    restore_info: Option<(String, bool)>,
}

#[async_trait]
impl Task for PathShimDeleteInverse {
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
            Ok(HandleList::PathShim(PathShimHandle::DeleteInverse(
                Box::from(DeleteInverseHandle::Restore {
                    scope: self.scope,
                    main_library_path: self.main_library_path,
                    name: self.name,
                    target_path: PathBuf::from(target_path_str),
                    is_gui,
                }),
            )))
        } else {
            Ok(HandleList::PathShim(PathShimHandle::DeleteInverse(
                Box::from(DeleteInverseHandle::None),
            )))
        }
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
    handle: DeleteHandle,
}

#[async_trait]
impl Handle for DeleteForwardHandle {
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
