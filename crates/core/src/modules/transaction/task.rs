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

pub trait TaskMode {}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Forward;
impl TaskMode for Forward {}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Inverse;
impl TaskMode for Inverse {}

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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TaskEnum {
    Forward(Task<Forward>),
    Inverse(Task<Inverse>),
}

impl From<Task<Forward>> for TaskEnum {
    fn from(task: Task<Forward>) -> Self {
        TaskEnum::Forward(task)
    }
}

impl From<Task<Inverse>> for TaskEnum {
    fn from(task: Task<Inverse>) -> Self {
        TaskEnum::Inverse(task)
    }
}

#[async_trait]
pub(crate) trait TaskGenerate<M: TaskMode> {
    async fn generate(&self) -> Result<Task<M>>;
}

#[async_trait]
pub(crate) trait TaskPrepare<M: TaskMode> {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<M>>>;
}

#[async_trait]
impl TaskPrepare<Forward> for Task<Forward> {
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
impl TaskPrepare<Inverse> for Task<Inverse> {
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

#[derive(Debug)]
pub enum ForwardHandle {
    Archive(archive::ForwardExtractHandle),
    DirCopy(dir::CopyForwardHandle),
    DirMove(dir::MoveForwardHandle),
    DirDelete(dir::DeleteForwardHandle),
    FileCopy(file::CopyForwardHandle),
    PathShimAdd(path_shim::AddForwardHandle),
    PathShimDelete(path_shim::DeleteForwardHandle),
    RegistryCreate(registry::CreateForwardHandle),
    RegistryRemove(registry::RemoveForwardHandle),
    ShortcutCreate(shortcut::CreateForwardHandle),
    ShortcutDelete(shortcut::DeleteForwardHandle),
}

#[derive(Debug)]
pub enum InverseHandle {
    ArchiveExtract(archive::InverseExtractHandle),
    DirCopy(dir::InverseCopyHandle),
    DirMove(dir::InverseMoveHandle),
    DirDelete(dir::InverseDeleteHandle),
    FileCopy(file::InverseCopyHandle),
    PathShimAdd(path_shim::InverseAddHandle),
    PathShimDelete(path_shim::InverseDeleteHandle),
    RegistryCreate(registry::InverseCreateHandle),
    RegistryRemove(registry::InverseRemoveHandle),
    ShortcutCreate(shortcut::InverseCreateHandle),
    ShortcutDelete(shortcut::InverseDeleteHandle),
}

pub trait TaskModeHandle: TaskMode {
    type Handle: std::fmt::Debug;
}

impl TaskModeHandle for Forward {
    type Handle = ForwardHandle;
}

impl TaskModeHandle for Inverse {
    type Handle = InverseHandle;
}

pub type TaskHandle<M> = <M as TaskModeHandle>::Handle;

#[async_trait]
pub trait TaskCommit<M: TaskMode>: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}
