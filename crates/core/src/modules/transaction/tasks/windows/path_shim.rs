use async_trait::async_trait;
use path_shim::{AddHandle, DeleteHandle, InitHandle};
use utils::path_shim;

use super::{Forward, HandleForwardEnum, HandleInverseEnum, Inverse, Task, TaskCommit};
use crate::{
    prelude::*,
    transaction::tasks::{Category, CategoryEnum, Handle, Mode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PathShim<M: Mode> {
    #[serde(rename = "path_shim.add")]
    Add(PathShimAdd<M>),
    #[serde(rename = "path_shim.delete")]
    Delete(PathShimDelete<M>),
}

impl Category<Forward> for PathShim<Forward> {
    fn resolve(self) -> Box<dyn Task<Forward>> {
        match self {
            PathShim::Add(task) => Box::new(task),
            PathShim::Delete(task) => Box::new(task),
        }
    }
}

impl Category<Inverse> for PathShim<Inverse> {
    fn resolve(self) -> Box<dyn Task<Inverse>> {
        match self {
            PathShim::Add(task) => Box::new(task),
            PathShim::Delete(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct PathShimAdd<M: Mode> {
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

#[async_trait]
impl Task<Forward> for PathShimAdd<Forward> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to check path shim state")?;
        let existed_before = handle.bin_path.exists();
        Ok(CategoryEnum::PathShim(PathShim::Add(PathShimAdd {
            task_mode: std::marker::PhantomData,
            scope: self.scope,
            main_library_path: self.main_library_path.clone(),
            name: self.name.clone(),
            target_path: PathBuf::default(),
            is_gui: false,
            existed_before: Some(existed_before),
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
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

        Ok(HandleForwardEnum::PathShimAdd(AddForwardHandle {
            init_handle,
            add_handle,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct AddForwardHandle {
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
impl Task<Inverse> for PathShimAdd<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        if self.existed_before.unwrap_or(true) {
            Ok(CategoryEnum::PathShim(PathShim::Add(PathShimAdd {
                task_mode: std::marker::PhantomData,
                scope: self.scope,
                main_library_path: self.main_library_path.clone(),
                name: self.name.clone(),
                target_path: self.target_path.clone(),
                is_gui: self.is_gui,
                existed_before: None,
            })))
        } else {
            Ok(CategoryEnum::PathShim(PathShim::Add(PathShimAdd {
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

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        if self.existed_before.unwrap_or(true) {
            Ok(HandleInverseEnum::PathShimAdd(AddInverseHandle::None))
        } else {
            Ok(HandleInverseEnum::PathShimAdd(AddInverseHandle::Delete {
                scope: self.scope,
                main_library_path: self.main_library_path.clone(),
                name: self.name.clone(),
            }))
        }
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
impl TaskCommit<Inverse> for AddInverseHandle {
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
pub(crate) struct PathShimDelete<M: Mode> {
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
impl Task<Forward> for PathShimDelete<Forward> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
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

        Ok(CategoryEnum::PathShim(PathShim::Delete(PathShimDelete {
            task_mode: std::marker::PhantomData,
            scope: self.scope,
            main_library_path: self.main_library_path.clone(),
            name: self.name.clone(),
            restore_info,
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let handle = path_shim::delete(self.scope, &self.main_library_path, &self.name)
            .context("Failed to add to path shim")?;
        Ok(HandleForwardEnum::PathShimDelete(DeleteForwardHandle {
            handle,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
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
impl Task<Inverse> for PathShimDelete<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        if let Some((target_path_str, is_gui)) = &self.restore_info {
            Ok(CategoryEnum::PathShim(PathShim::Delete(PathShimDelete {
                task_mode: std::marker::PhantomData,
                scope: self.scope,
                main_library_path: self.main_library_path.clone(),
                name: self.name.clone(),
                restore_info: Some((target_path_str.clone(), *is_gui)),
            })))
        } else {
            Ok(CategoryEnum::PathShim(PathShim::Delete(PathShimDelete {
                task_mode: std::marker::PhantomData,
                scope: Scope::CurrentUser,
                main_library_path: PathBuf::default(),
                name: String::new(),
                restore_info: None,
            })))
        }
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        if let Some((target_path_str, is_gui)) = &self.restore_info {
            Ok(HandleInverseEnum::PathShimDelete(
                DeleteInverseHandle::Restore {
                    scope: self.scope,
                    main_library_path: self.main_library_path.clone(),
                    name: self.name.clone(),
                    target_path: PathBuf::from(target_path_str),
                    is_gui: *is_gui,
                },
            ))
        } else {
            Ok(HandleInverseEnum::PathShimDelete(DeleteInverseHandle::None))
        }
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
impl TaskCommit<Inverse> for DeleteInverseHandle {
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
