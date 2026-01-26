use appporter_utils::path_shim;
use async_trait::async_trait;

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PathShim {
    #[serde(rename = "path_shim.add")]
    Add {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
        target_path: PathBuf,
        is_gui: bool,
    },
    #[serde(rename = "path_shim.delete")]
    Delete {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
    },
}

pub(crate) use path_shim::{AddHandle, DeleteHandle, InitHandle};

#[derive(Debug)]
struct AddCommit {
    init_handle: Option<InitHandle>,
    add_handle: AddHandle,
}

#[async_trait]
impl TaskCommit for AddCommit {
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
struct DeleteCommit {
    handle: DeleteHandle,
}

#[async_trait]
impl TaskCommit for DeleteCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to add to path shim")?;
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for PathShim {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        match self {
            PathShim::Add {
                scope,
                main_library_path,
                name,
                target_path,
                is_gui,
            } => {
                let init_handle = path_shim::init(*scope, main_library_path)
                    .context("Failed to add to path shim")?;

                let add_handle =
                    path_shim::add(*scope, main_library_path, name, target_path, *is_gui)
                        .await
                        .context("Failed to add to path shim")?;

                Ok(Box::new(AddCommit {
                    init_handle,
                    add_handle,
                }))
            }

            PathShim::Delete {
                scope,
                main_library_path,
                name,
            } => {
                let handle = path_shim::delete(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;
                Ok(Box::new(DeleteCommit { handle }))
            }
        }
    }
}

#[derive(Debug)]
enum InverseCommit {
    Delete {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
    },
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
impl TaskInverseCommit for InverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            InverseCommit::Delete {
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
            InverseCommit::Restore {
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
            InverseCommit::None => {}
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for PathShim {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            PathShim::Add {
                scope,
                main_library_path,
                name,
                ..
            } => {
                let handle = path_shim::delete(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;

                if handle.bin_path.exists() {
                    Ok(Box::new(InverseCommit::None))
                } else {
                    Ok(Box::new(InverseCommit::Delete {
                        scope: *scope,
                        main_library_path: main_library_path.clone(),
                        name: name.clone(),
                    }))
                }
            }
            PathShim::Delete {
                scope,
                main_library_path,
                name,
            } => {
                let handle = path_shim::delete(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;

                if handle.shim_config_path.exists() {
                    let target_path_str = tokio::fs::read_to_string(&handle.shim_config_path)
                        .await
                        .context("Invalid path")?;

                    Ok(Box::new(InverseCommit::Restore {
                        scope: *scope,
                        main_library_path: main_library_path.clone(),
                        name: name.clone(),
                        target_path: PathBuf::from(target_path_str),
                        is_gui: false,
                    }))
                } else {
                    Ok(Box::new(InverseCommit::None))
                }
            }
        }
    }
}
