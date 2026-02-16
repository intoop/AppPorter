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
pub enum Task<M: TaskMode> {
    Archive(Archive<M>),
    Dir(Dir<M>),
    File(File<M>),
    PathShim(PathShim<M>),
    Registry(Registry<M>),
    Shortcut(Shortcut<M>),
}

impl<M: TaskMode> From<Archive<M>> for Task<M> {
    fn from(t: Archive<M>) -> Self {
        Task::Archive(t)
    }
}

impl<M: TaskMode> From<Dir<M>> for Task<M> {
    fn from(t: Dir<M>) -> Self {
        Task::Dir(t)
    }
}

impl<M: TaskMode> From<File<M>> for Task<M> {
    fn from(t: File<M>) -> Self {
        Task::File(t)
    }
}

impl<M: TaskMode> From<PathShim<M>> for Task<M> {
    fn from(t: PathShim<M>) -> Self {
        Task::PathShim(t)
    }
}

impl<M: TaskMode> From<Registry<M>> for Task<M> {
    fn from(t: Registry<M>) -> Self {
        Task::Registry(t)
    }
}

impl<M: TaskMode> From<Shortcut<M>> for Task<M> {
    fn from(t: Shortcut<M>) -> Self {
        Task::Shortcut(t)
    }
}

pub trait TaskMode {}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Forward;
impl TaskMode for Forward {}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Inverse;
impl TaskMode for Inverse {}

#[async_trait]
pub(crate) trait TaskPrepare<M: TaskMode> {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<M>>>;
}

#[async_trait]
pub(crate) trait TaskGenerate<M: TaskMode> {
    async fn generate(&self) -> Result<Task<M>>;
}

#[async_trait]
pub trait TaskCommit<M: TaskMode>: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}
