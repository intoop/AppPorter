pub mod archive;
pub mod dir;
pub mod file;
pub mod path_shim;
pub mod registry;
pub mod shortcut;

pub use archive::Archive;
use async_trait::async_trait;
pub use dir::Dir;
pub use file::File;
pub use path_shim::PathShim;
pub use registry::{Registry, RegistryKeyPath};
pub use shortcut::{Shortcut, ShortcutPath};

use super::progress;
use crate::prelude::*;

#[async_trait]
pub trait TaskCommit: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(untagged)]
pub enum Task {
    Archive(Archive),
    Dir(Dir),
    File(File),
    PathShim(PathShim),
    Registry(Registry),
    Shortcut(Shortcut),
}

impl From<Archive> for Task {
    fn from(t: Archive) -> Self {
        Task::Archive(t)
    }
}

impl From<Dir> for Task {
    fn from(t: Dir) -> Self {
        Task::Dir(t)
    }
}

impl From<File> for Task {
    fn from(t: File) -> Self {
        Task::File(t)
    }
}

impl From<PathShim> for Task {
    fn from(t: PathShim) -> Self {
        Task::PathShim(t)
    }
}

impl From<Registry> for Task {
    fn from(t: Registry) -> Self {
        Task::Registry(t)
    }
}

impl From<Shortcut> for Task {
    fn from(t: Shortcut) -> Self {
        Task::Shortcut(t)
    }
}

#[async_trait]
pub(crate) trait TaskExecute {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>>;
}

#[async_trait]
impl TaskExecute for Task {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        match self {
            Task::Archive(task) => task.prepare().await,
            Task::Dir(task) => task.prepare().await,
            Task::File(task) => task.prepare().await,
            Task::PathShim(task) => task.prepare().await,
            Task::Registry(task) => task.prepare().await,
            Task::Shortcut(task) => task.prepare().await,
        }
    }
}

#[async_trait]
pub(crate) trait TaskInverseCommit: Send + std::fmt::Debug {
    async fn commit_inverse(self: Box<Self>) -> Result<()>;
}

#[async_trait]
pub(crate) trait TaskInverseExecute {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>>;
}

#[async_trait]
impl TaskInverseExecute for Task {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            Task::Archive(task) => task.prepare_inverse().await,
            Task::Dir(task) => task.prepare_inverse().await,
            Task::File(task) => task.prepare_inverse().await,
            Task::PathShim(task) => task.prepare_inverse().await,
            Task::Registry(task) => task.prepare_inverse().await,
            Task::Shortcut(task) => task.prepare_inverse().await,
        }
    }
}
