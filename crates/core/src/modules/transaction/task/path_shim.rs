use async_trait::async_trait;
use utils::path_shim;

use super::{
    Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollback,
};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PathShim<M: TaskMode> {
    #[serde(rename = "path_shim.add")]
    Add(Add<M>),
    #[serde(rename = "path_shim.delete")]
    Delete(Delete<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for PathShim<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            PathShim::Add(task) => task.prepare().await,
            PathShim::Delete(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for PathShim<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            PathShim::Add(task) => task.prepare().await,
            PathShim::Delete(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Forward> for PathShim<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            PathShim::Add(task) => task.get_rollback_task().await,
            PathShim::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Inverse> for PathShim<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            PathShim::Add(task) => task.get_rollback_task().await,
            PathShim::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Add<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    target_path: PathBuf,
    is_gui: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    existed_before: Option<bool>,
}

pub(crate) use path_shim::{AddHandle, DeleteHandle, InitHandle};

#[async_trait]
impl TaskRollback<Forward> for Add<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Add {
                task_mode: _,
                scope,
                main_library_path,
                name,
                target_path: _,
                is_gui: _,
                existed_before: _,
            } => {
                let handle = path_shim::delete(*scope, main_library_path, name)
                    .context("Failed to check path shim state")?;
                let existed_before = handle.bin_path.exists();
                Ok(super::Task::PathShim(PathShim::Add(Add {
                    task_mode: std::marker::PhantomData,
                    scope: *scope,
                    main_library_path: main_library_path.clone(),
                    name: name.clone(),
                    target_path: PathBuf::default(),
                    is_gui: false,
                    existed_before: Some(existed_before),
                })))
            }
        }
    }
}

#[async_trait]
impl TaskPrepare<Forward> for Add<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Add {
                task_mode: _,
                scope,
                main_library_path,
                name,
                target_path,
                is_gui,
                existed_before: _,
            } => {
                let init_handle = path_shim::init(*scope, main_library_path)
                    .context("Failed to add to path shim")?;

                let add_handle =
                    path_shim::add(*scope, main_library_path, name, target_path, *is_gui)
                        .await
                        .context("Failed to add to path shim")?;

                Ok(ForwardHandle::PathShimAdd(AddForwardHandle {
                    init_handle,
                    add_handle,
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct AddForwardHandle {
    init_handle: Option<InitHandle>,
    add_handle: AddHandle,
}

#[async_trait]
impl TaskCommit<Forward> for AddForwardHandle {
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

#[async_trait]
impl TaskRollback<Inverse> for Add<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Add {
                task_mode: _,
                scope,
                main_library_path,
                name,
                target_path,
                is_gui,
                existed_before,
            } => {
                if existed_before.unwrap_or(true) {
                    Ok(super::Task::PathShim(PathShim::Add(Add {
                        task_mode: std::marker::PhantomData,
                        scope: *scope,
                        main_library_path: main_library_path.clone(),
                        name: name.clone(),
                        target_path: target_path.clone(),
                        is_gui: *is_gui,
                        existed_before: None,
                    })))
                } else {
                    Ok(super::Task::PathShim(PathShim::Add(Add {
                        task_mode: std::marker::PhantomData,
                        scope: *scope,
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
}

#[async_trait]
impl TaskPrepare<Inverse> for Add<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Add {
                task_mode: _,
                scope,
                main_library_path,
                name,
                target_path: _,
                is_gui: _,
                existed_before,
            } => {
                if existed_before.unwrap_or(true) {
                    Ok(InverseHandle::PathShimAdd(InverseAddHandle::None))
                } else {
                    Ok(InverseHandle::PathShimAdd(InverseAddHandle::Delete {
                        scope: *scope,
                        main_library_path: main_library_path.clone(),
                        name: name.clone(),
                    }))
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum InverseAddHandle {
    Delete {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
    },
    None,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseAddHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            InverseAddHandle::Delete {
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
            InverseAddHandle::None => {}
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Delete<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_info: Option<(String, bool)>,
}

#[async_trait]
impl TaskRollback<Forward> for Delete<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Delete {
                task_mode: _,
                scope,
                main_library_path,
                name,
                restore_info: _,
            } => {
                let handle = path_shim::delete(*scope, main_library_path, name)
                    .context("Failed to check path shim state")?;

                let restore_info = if handle.shim_config_path.exists() {
                    let target_path_str = tokio::fs::read_to_string(&handle.shim_config_path)
                        .await
                        .context("Invalid path")?;
                    Some((target_path_str, false))
                } else {
                    None
                };

                Ok(super::Task::PathShim(PathShim::Delete(Delete {
                    task_mode: std::marker::PhantomData,
                    scope: *scope,
                    main_library_path: main_library_path.clone(),
                    name: name.clone(),
                    restore_info,
                })))
            }
        }
    }
}

#[async_trait]
impl TaskPrepare<Forward> for Delete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Delete {
                task_mode: _,
                scope,
                main_library_path,
                name,
                restore_info: _,
            } => {
                let handle = path_shim::delete(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;
                Ok(ForwardHandle::PathShimDelete(DeleteForwardHandle {
                    handle,
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct DeleteForwardHandle {
    handle: DeleteHandle,
}

#[async_trait]
impl TaskCommit<Forward> for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to add to path shim")?;
        Ok(())
    }
}

#[async_trait]
impl TaskRollback<Inverse> for Delete<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Delete {
                task_mode: _,
                scope,
                main_library_path,
                name,
                restore_info,
            } => {
                if let Some((target_path_str, is_gui)) = restore_info {
                    Ok(super::Task::PathShim(PathShim::Delete(Delete {
                        task_mode: std::marker::PhantomData,
                        scope: *scope,
                        main_library_path: main_library_path.clone(),
                        name: name.clone(),
                        restore_info: Some((target_path_str.clone(), *is_gui)),
                    })))
                } else {
                    Ok(super::Task::PathShim(PathShim::Delete(Delete {
                        task_mode: std::marker::PhantomData,
                        scope: Scope::CurrentUser,
                        main_library_path: PathBuf::default(),
                        name: String::new(),
                        restore_info: None,
                    })))
                }
            }
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Delete<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Delete {
                task_mode: _,
                scope,
                main_library_path,
                name,
                restore_info,
            } => {
                if let Some((target_path_str, is_gui)) = restore_info {
                    Ok(InverseHandle::PathShimDelete(
                        InverseDeleteHandle::Restore {
                            scope: *scope,
                            main_library_path: main_library_path.clone(),
                            name: name.clone(),
                            target_path: PathBuf::from(target_path_str),
                            is_gui: *is_gui,
                        },
                    ))
                } else {
                    Ok(InverseHandle::PathShimDelete(InverseDeleteHandle::None))
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum InverseDeleteHandle {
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
impl TaskCommit<Inverse> for InverseDeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            InverseDeleteHandle::Restore {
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
            InverseDeleteHandle::None => {}
        }
        Ok(())
    }
}
