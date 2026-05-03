use path_shim::{AddHandle, DeleteHandle, InitHandle};
use utils::windows::path_shim;

use crate::{
    prelude::*,
    transaction::tasks::{
        TaskList, Handle, Task, TaskDirection, HandleList, impl_task_category, impl_handle_category,
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PathShim {
    #[serde(rename = "path_shim.add")]
    Add(PathShimAdd),
    #[serde(rename = "path_shim.delete")]
    Delete(PathShimDelete),
}
impl_task_category!(PathShim { Add, Delete });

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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct PathShimAdd {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    target_path: PathBuf,
    is_gui: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    existed_before: Option<bool>,
}

#[async_trait]
impl Task for PathShimAdd {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
                    .context("Failed to check path shim state")?;
                let existed_before = handle.bin_path.exists();
                Ok(TaskList::PathShim(PathShim::Add(PathShimAdd {
                    direction: Some(TaskDirection::Inverse),
                    scope: self.scope,
                    main_library_path: self.main_library_path.clone(),
                    name: self.name.clone(),
                    target_path: PathBuf::default(),
                    is_gui: false,
                    existed_before: Some(existed_before),
                })))
            }
            TaskDirection::Inverse => {
                if self.existed_before.unwrap_or(true) {
                    Ok(TaskList::PathShim(PathShim::Add(PathShimAdd {
                        direction: None,
                        scope: self.scope,
                        main_library_path: self.main_library_path.clone(),
                        name: self.name.clone(),
                        target_path: self.target_path.clone(),
                        is_gui: self.is_gui,
                        existed_before: None,
                    })))
                } else {
                    Ok(TaskList::PathShim(PathShim::Add(PathShimAdd {
                        direction: None,
                        scope: self.scope,
                        main_library_path: PathBuf::default(),
                        name: String::new(),
                        target_path: PathBuf::default(),
                        is_gui: false,
                        existed_before: None,
                    })))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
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
            TaskDirection::Inverse => {
                if self.existed_before.unwrap_or(true) {
                    Ok(HandleList::PathShim(PathShimHandle::AddInverse(Box::from(
                        AddInverseHandle::None,
                    ))))
                } else {
                    Ok(HandleList::PathShim(PathShimHandle::AddInverse(Box::from(
                        AddInverseHandle::Delete {
                            scope: self.scope,
                            main_library_path: self.main_library_path.clone(),
                            name: self.name.clone(),
                        },
                    ))))
                }
            }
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct PathShimDelete {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_info: Option<(String, bool)>,
}

#[async_trait]
impl Task for PathShimDelete {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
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

                Ok(TaskList::PathShim(PathShim::Delete(PathShimDelete {
                    direction: Some(TaskDirection::Inverse),
                    scope: self.scope,
                    main_library_path: self.main_library_path.clone(),
                    name: self.name.clone(),
                    restore_info,
                })))
            }
            TaskDirection::Inverse => {
                if let Some((target_path_str, is_gui)) = &self.restore_info {
                    Ok(TaskList::PathShim(PathShim::Delete(PathShimDelete {
                        direction: None,
                        scope: self.scope,
                        main_library_path: self.main_library_path.clone(),
                        name: self.name.clone(),
                        restore_info: Some((target_path_str.clone(), *is_gui)),
                    })))
                } else {
                    Ok(TaskList::PathShim(PathShim::Delete(PathShimDelete {
                        direction: None,
                        scope: Scope::CurrentUser,
                        main_library_path: PathBuf::default(),
                        name: String::new(),
                        restore_info: None,
                    })))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
                    .context("Failed to add to path shim")?;
                Ok(HandleList::PathShim(PathShimHandle::DeleteForward(
                    Box::from(DeleteForwardHandle { handle }),
                )))
            }
            TaskDirection::Inverse => {
                if let Some((target_path_str, is_gui)) = &self.restore_info {
                    Ok(HandleList::PathShim(PathShimHandle::DeleteInverse(
                        Box::from(DeleteInverseHandle::Restore {
                            scope: self.scope,
                            main_library_path: self.main_library_path.clone(),
                            name: self.name.clone(),
                            target_path: PathBuf::from(target_path_str),
                            is_gui: *is_gui,
                        }),
                    )))
                } else {
                    Ok(HandleList::PathShim(PathShimHandle::DeleteInverse(
                        Box::from(DeleteInverseHandle::None),
                    )))
                }
            }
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
