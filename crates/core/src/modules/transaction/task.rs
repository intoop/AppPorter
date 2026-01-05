mod archive;
mod dir;
mod path_shim;
mod registry;
mod shortcut;

pub(crate) use archive::Archive;
use async_trait::async_trait;
pub(crate) use dir::Dir;
pub(crate) use path_shim::PathShim;
pub(crate) use registry::{Registry, RegistryKeyPath};
pub(crate) use shortcut::{Shortcut, ShortcutPath};

use super::{Transaction, progress};
use crate::prelude::*;

#[async_trait]
pub(crate) trait TaskCommit: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Task {
    Archive(Archive),
    Dir(Dir),
    PathShim(PathShim),
    Registry(Registry),
    Shortcut(Shortcut),
    Inverse(Box<Task>),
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

impl Transaction {
    pub(super) async fn prepare_task(
        &mut self,
        index: usize,
    ) -> Result<Box<dyn TaskCommit>> {
        self.tasks[index].prepare().await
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
            Task::PathShim(task) => task.prepare().await,
            Task::Registry(task) => task.prepare().await,
            Task::Shortcut(task) => task.prepare().await,
            Task::Inverse(task) => {
                let inverse_commit = task.prepare_inverse().await?;
                Ok(Box::new(InverseTaskCommit(inverse_commit)))
            }
        }
    }
}

#[derive(Debug)]
struct InverseTaskCommit(Box<dyn TaskInverseCommit>);

#[async_trait]
impl TaskCommit for InverseTaskCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.0.commit_inverse().await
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
            Task::PathShim(task) => task.prepare_inverse().await,
            Task::Registry(task) => task.prepare_inverse().await,
            Task::Shortcut(task) => task.prepare_inverse().await,
            Task::Inverse(task) => {
                let forward_commit = task.prepare().await?;
                Ok(Box::new(InverseTaskInverseCommit(forward_commit)))
            }
        }
    }
}

#[derive(Debug)]
struct InverseTaskInverseCommit(Box<dyn TaskCommit>);

#[async_trait]
impl TaskInverseCommit for InverseTaskInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        self.0.commit().await
    }
}
