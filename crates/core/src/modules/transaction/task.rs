pub mod archive;
pub mod dir;
pub mod file;
pub mod path_shim;
pub mod registry;
pub mod shortcut;

use archive::Archive;
use async_trait::async_trait;
use dir::Dir;
use file::File;
use path_shim::PathShim;
use registry::Registry;
use shortcut::Shortcut;

use super::progress;
use crate::prelude::*;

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

pub trait TaskMode {}
#[derive(Debug, Clone, Copy)]
pub struct Forward;
impl TaskMode for Forward {}
#[derive(Debug, Clone, Copy)]
pub struct Inverse;
impl TaskMode for Inverse {}

#[async_trait]
pub(crate) trait TaskPrepare<M: TaskMode> {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<M>>>;
}

#[async_trait]
pub(crate) trait TaskGenerate<M: TaskMode> {
    async fn generate(&self) -> Result<Task>;
}

#[async_trait]
impl TaskGenerate<Inverse> for Task {
    async fn generate(&self) -> Result<Task> {
        match self {
            Task::Archive(task) => task.generate().await,
            Task::Dir(task) => task.generate().await,
            Task::File(task) => task.generate().await,
            Task::PathShim(task) => task.generate().await,
            Task::Registry(task) => task.generate().await,
            Task::Shortcut(task) => task.generate().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Forward> for Task {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<Forward>>> {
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
impl TaskPrepare<Inverse> for Task {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<Inverse>>> {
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
pub trait TaskCommit<M: TaskMode>: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}
