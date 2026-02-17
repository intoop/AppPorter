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
    Add(PathShimAdd<M>),
    #[serde(rename = "path_shim.delete")]
    Delete(PathShimDelete<M>),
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
pub struct PathShimAdd<M: TaskMode> {
    #[serde(skip)]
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
impl TaskRollback<Forward> for PathShimAdd<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to check path shim state")?;
        let existed_before = handle.bin_path.exists();
        Ok(super::Task::PathShim(PathShim::Add(PathShimAdd {
            task_mode: std::marker::PhantomData,
            scope: self.scope,
            main_library_path: self.main_library_path.clone(),
            name: self.name.clone(),
            target_path: PathBuf::default(),
            is_gui: false,
            existed_before: Some(existed_before),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for PathShimAdd<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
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

        Ok(ForwardHandle::PathShimAdd(PathShimAddForwardHandle {
            init_handle,
            add_handle,
        }))
    }
}

#[derive(Debug)]
pub struct PathShimAddForwardHandle {
    init_handle: Option<InitHandle>,
    add_handle: AddHandle,
}

#[async_trait]
impl TaskCommit<Forward> for PathShimAddForwardHandle {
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
impl TaskRollback<Inverse> for PathShimAdd<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        if self.existed_before.unwrap_or(true) {
            Ok(super::Task::PathShim(PathShim::Add(PathShimAdd {
                task_mode: std::marker::PhantomData,
                scope: self.scope,
                main_library_path: self.main_library_path.clone(),
                name: self.name.clone(),
                target_path: self.target_path.clone(),
                is_gui: self.is_gui,
                existed_before: None,
            })))
        } else {
            Ok(super::Task::PathShim(PathShim::Add(PathShimAdd {
                task_mode: std::marker::PhantomData,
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

#[async_trait]
impl TaskPrepare<Inverse> for PathShimAdd<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        if self.existed_before.unwrap_or(true) {
            Ok(InverseHandle::PathShimAdd(PathShimAddInverseHandle::None))
        } else {
            Ok(InverseHandle::PathShimAdd(
                PathShimAddInverseHandle::Delete {
                    scope: self.scope,
                    main_library_path: self.main_library_path.clone(),
                    name: self.name.clone(),
                },
            ))
        }
    }
}

#[derive(Debug)]
pub enum PathShimAddInverseHandle {
    Delete {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
    },
    None,
}

#[async_trait]
impl TaskCommit<Inverse> for PathShimAddInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            PathShimAddInverseHandle::Delete {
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
            PathShimAddInverseHandle::None => {}
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct PathShimDelete<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    scope: Scope,
    main_library_path: PathBuf,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_info: Option<(String, bool)>,
}

#[async_trait]
impl TaskRollback<Forward> for PathShimDelete<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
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

        Ok(super::Task::PathShim(PathShim::Delete(PathShimDelete {
            task_mode: std::marker::PhantomData,
            scope: self.scope,
            main_library_path: self.main_library_path.clone(),
            name: self.name.clone(),
            restore_info,
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for PathShimDelete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to add to path shim")?;
        Ok(ForwardHandle::PathShimDelete(PathShimDeleteForwardHandle {
            handle,
        }))
    }
}

#[derive(Debug)]
pub struct PathShimDeleteForwardHandle {
    handle: DeleteHandle,
}

#[async_trait]
impl TaskCommit<Forward> for PathShimDeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to add to path shim")?;
        Ok(())
    }
}

#[async_trait]
impl TaskRollback<Inverse> for PathShimDelete<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        if let Some((target_path_str, is_gui)) = &self.restore_info {
            Ok(super::Task::PathShim(PathShim::Delete(PathShimDelete {
                task_mode: std::marker::PhantomData,
                scope: self.scope,
                main_library_path: self.main_library_path.clone(),
                name: self.name.clone(),
                restore_info: Some((target_path_str.clone(), *is_gui)),
            })))
        } else {
            Ok(super::Task::PathShim(PathShim::Delete(PathShimDelete {
                task_mode: std::marker::PhantomData,
                scope: Scope::CurrentUser,
                main_library_path: PathBuf::default(),
                name: String::new(),
                restore_info: None,
            })))
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for PathShimDelete<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        if let Some((target_path_str, is_gui)) = &self.restore_info {
            Ok(InverseHandle::PathShimDelete(
                PathShimDeleteInverseHandle::Restore {
                    scope: self.scope,
                    main_library_path: self.main_library_path.clone(),
                    name: self.name.clone(),
                    target_path: PathBuf::from(target_path_str),
                    is_gui: *is_gui,
                },
            ))
        } else {
            Ok(InverseHandle::PathShimDelete(
                PathShimDeleteInverseHandle::None,
            ))
        }
    }
}

#[derive(Debug)]
pub enum PathShimDeleteInverseHandle {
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
impl TaskCommit<Inverse> for PathShimDeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            PathShimDeleteInverseHandle::Restore {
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
            PathShimDeleteInverseHandle::None => {}
        }
        Ok(())
    }
}
