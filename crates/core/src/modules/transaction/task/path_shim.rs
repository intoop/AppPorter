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

pub(crate) use path_shim::{PathShimAddHandle, PathShimDeleteHandle, PathShimInitHandle};

#[derive(Debug)]
struct PathShimAddCommit {
    init_handle: Option<PathShimInitHandle>,
    add_handle: PathShimAddHandle,
}

#[async_trait]
impl TaskCommit for PathShimAddCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        path_shim::init_commit(self.init_handle).context("Failed to add to path shim")?;

        path_shim::add_commit(self.add_handle)
            .await
            .context("Failed to add to path shim")?;
        Ok(())
    }
}

#[derive(Debug)]
struct PathShimDeleteCommit {
    handle: PathShimDeleteHandle,
}

#[async_trait]
impl TaskCommit for PathShimDeleteCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        path_shim::delete_commit(self.handle)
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
                let init_handle = path_shim::init_prepare(*scope, main_library_path)
                    .context("Failed to add to path shim")?;

                let add_handle =
                    path_shim::add_prepare(*scope, main_library_path, name, target_path, *is_gui)
                        .await
                        .context("Failed to add to path shim")?;

                Ok(Box::new(PathShimAddCommit {
                    init_handle,
                    add_handle,
                }))
            }

            PathShim::Delete {
                scope,
                main_library_path,
                name,
            } => {
                let handle = path_shim::delete_prepare(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;
                Ok(Box::new(PathShimDeleteCommit { handle }))
            }
        }
    }
}

#[derive(Debug)]
enum PathShimInverseCommit {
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
impl TaskInverseCommit for PathShimInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            PathShimInverseCommit::Delete {
                scope,
                main_library_path,
                name,
            } => {
                let handle = path_shim::delete_prepare(scope, &main_library_path, &name)
                    .context("Failed to add to path shim")?;
                path_shim::delete_commit(handle)
                    .await
                    .context("Failed to add to path shim")?;
            }
            PathShimInverseCommit::Restore {
                scope,
                main_library_path,
                name,
                target_path,
                is_gui,
            } => {
                let handle =
                    path_shim::add_prepare(scope, &main_library_path, &name, &target_path, is_gui)
                        .await
                        .context("Failed to add to path shim")?;
                path_shim::add_commit(handle)
                    .await
                    .context("Failed to add to path shim")?;
            }
            PathShimInverseCommit::None => {}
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
                let handle = path_shim::delete_prepare(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;

                if handle.bin_path.exists() {
                    Ok(Box::new(PathShimInverseCommit::None))
                } else {
                    Ok(Box::new(PathShimInverseCommit::Delete {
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
                let handle = path_shim::delete_prepare(*scope, main_library_path, name)
                    .context("Failed to add to path shim")?;

                if handle.shim_config_path.exists() {
                    let target_path_str = tokio::fs::read_to_string(&handle.shim_config_path)
                        .await
                        .context("Invalid path")?;

                    Ok(Box::new(PathShimInverseCommit::Restore {
                        scope: *scope,
                        main_library_path: main_library_path.clone(),
                        name: name.clone(),
                        target_path: PathBuf::from(target_path_str),
                        is_gui: false,
                    }))
                } else {
                    Ok(Box::new(PathShimInverseCommit::None))
                }
            }
        }
    }
}
