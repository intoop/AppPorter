mod archive;
mod dir;
mod path_shim;
mod registry;
mod shortcut;

pub(crate) use archive::ArchiveTask;
use async_trait::async_trait;
pub(crate) use dir::DirTask;
pub(crate) use path_shim::PathShimTask;
pub(crate) use registry::{RegistryError, RegistryKeyPath, RegistryTask};
pub(crate) use shortcut::{ShortcutPath, ShortcutTask};

use super::*;
use crate::prelude::*;

#[async_trait]
pub(crate) trait TaskCommit: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> TransactionResult<()>;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Task {
    Archive(ArchiveTask),
    Dir(DirTask),
    PathShim(PathShimTask),
    Registry(RegistryTask),
    Shortcut(ShortcutTask),
}

impl Transaction {
    pub(super) async fn prepare_task(
        &mut self,
        index: usize,
    ) -> TransactionResult<Box<dyn TaskCommit>> {
        self.tasks[index].prepare().await
    }
}

#[async_trait]
pub(crate) trait TaskExecute {
    async fn prepare(&self) -> TransactionResult<Box<dyn TaskCommit>>;
}

#[async_trait]
impl TaskExecute for Task {
    async fn prepare(&self) -> TransactionResult<Box<dyn TaskCommit>> {
        match self {
            Task::Archive(task) => task.prepare().await,
            Task::Dir(task) => task.prepare().await,
            Task::PathShim(task) => task.prepare().await,
            Task::Registry(task) => task.prepare().await,
            Task::Shortcut(task) => task.prepare().await,
        }
    }
}

#[async_trait]
pub(crate) trait TaskInverseCommit: Send + std::fmt::Debug {
    async fn commit_inverse(self: Box<Self>) -> TransactionResult<()>;
}

#[async_trait]
pub(crate) trait TaskInverseExecute {
    async fn prepare_inverse(&self) -> TransactionResult<Box<dyn TaskInverseCommit>>;
}

#[async_trait]
impl TaskInverseExecute for Task {
    async fn prepare_inverse(&self) -> TransactionResult<Box<dyn TaskInverseCommit>> {
        match self {
            Task::Archive(task) => task.prepare_inverse().await,
            Task::Dir(task) => task.prepare_inverse().await,
            Task::PathShim(task) => task.prepare_inverse().await,
            Task::Registry(task) => task.prepare_inverse().await,
            Task::Shortcut(task) => task.prepare_inverse().await,
        }
    }
}
