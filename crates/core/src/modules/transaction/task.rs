pub mod app;
pub mod archive;
pub mod dir;
pub mod file;
pub mod path_shim;
pub mod registry;
pub mod shortcut;

use app::App;
use archive::Archive;
use async_trait::async_trait;
use dir::Dir;
use file::File;
use path_shim::PathShim;
use registry::Registry;
use shortcut::Shortcut;

use super::progress;
use crate::prelude::*;

pub trait TaskMode {
    type Inverse: TaskMode;
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub struct Forward;
impl TaskMode for Forward {
    type Inverse = Inverse;
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub struct Inverse;
impl TaskMode for Inverse {
    type Inverse = Forward;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(untagged)]
pub enum Task<M: TaskMode> {
    App(App<M>),
    Archive(Archive<M>),
    Dir(Dir<M>),
    File(File<M>),
    PathShim(PathShim<M>),
    Registry(Registry<M>),
    Shortcut(Shortcut<M>),
}

impl<M: TaskMode> From<App<M>> for Task<M> {
    fn from(t: App<M>) -> Self {
        Task::App(t)
    }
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

impl TaskEnum {
    pub async fn prepare(self) -> Result<HandleEnum> {
        Ok(match self {
            TaskEnum::Forward(task) => HandleEnum::Forward(task.prepare().await?),
            TaskEnum::Inverse(task) => HandleEnum::Inverse(task.prepare().await?),
        })
    }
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
pub trait TaskRollback<M: TaskMode> {
    async fn get_rollback_task(&self) -> Result<Task<M::Inverse>>;
}

#[async_trait]
pub(crate) trait TaskPrepare<M: TaskHandleMode> {
    async fn prepare(&self) -> Result<TaskHandle<M>>;
}

#[async_trait]
impl TaskRollback<Forward> for Task<Forward> {
    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        match self {
            Task::App(task) => task.get_rollback_task().await,
            Task::Archive(task) => task.get_rollback_task().await,
            Task::Dir(task) => task.get_rollback_task().await,
            Task::File(task) => task.get_rollback_task().await,
            Task::PathShim(task) => task.get_rollback_task().await,
            Task::Registry(task) => task.get_rollback_task().await,
            Task::Shortcut(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Inverse> for Task<Inverse> {
    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        match self {
            Task::App(task) => task.get_rollback_task().await,
            Task::Archive(task) => task.get_rollback_task().await,
            Task::Dir(task) => task.get_rollback_task().await,
            Task::File(task) => task.get_rollback_task().await,
            Task::PathShim(task) => task.get_rollback_task().await,
            Task::Registry(task) => task.get_rollback_task().await,
            Task::Shortcut(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Forward> for Task<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Task::App(task) => task.prepare().await,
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
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Task::App(task) => task.prepare().await,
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
    AppCreate(app::AppCreateForwardHandle),
    AppRemove(app::AppRemoveForwardHandle),
    AppModify(app::AppModifyForwardHandle),
    Archive(archive::ArchiveExtractForwardHandle),
    DirCopy(dir::DirCopyForwardHandle),
    DirMove(dir::DirMoveForwardHandle),
    DirDelete(dir::DirDeleteForwardHandle),
    FileCopy(file::FileCopyForwardHandle),
    PathShimAdd(path_shim::PathShimAddForwardHandle),
    PathShimDelete(path_shim::PathShimDeleteForwardHandle),
    RegistryCreate(registry::RegistryCreateForwardHandle),
    RegistryRemove(registry::RegistryRemoveForwardHandle),
    ShortcutCreate(Box<shortcut::ShortcutCreateForwardHandle>),
    ShortcutDelete(shortcut::ShortcutDeleteForwardHandle),
}

#[derive(Debug)]
pub enum InverseHandle {
    AppCreate(app::AppCreateInverseHandle),
    AppRemove(app::AppRemoveInverseHandle),
    AppModify(app::AppModifyInverseHandle),
    ArchiveExtract(archive::ArchiveExtractInverseHandle),
    DirCopy(dir::DirCopyInverseHandle),
    DirMove(dir::DirMoveInverseHandle),
    DirDelete(dir::DirDeleteInverseHandle),
    FileCopy(file::FileCopyInverseHandle),
    PathShimAdd(path_shim::PathShimAddInverseHandle),
    PathShimDelete(path_shim::PathShimDeleteInverseHandle),
    RegistryCreate(registry::RegistryCreateInverseHandle),
    RegistryRemove(registry::RegistryRemoveInverseHandle),
    ShortcutCreate(shortcut::ShortcutCreateInverseHandle),
    ShortcutDelete(shortcut::ShortcutDeleteInverseHandle),
}

pub trait TaskHandleMode: TaskMode {
    type Handle: std::fmt::Debug;
}

impl TaskHandleMode for Forward {
    type Handle = ForwardHandle;
}

impl TaskHandleMode for Inverse {
    type Handle = InverseHandle;
}

pub type TaskHandle<M> = <M as TaskHandleMode>::Handle;

#[derive(Debug)]
pub enum HandleEnum {
    Forward(ForwardHandle),
    Inverse(InverseHandle),
}

impl HandleEnum {
    pub async fn commit(self) -> Result<()> {
        match self {
            HandleEnum::Forward(h) => Box::new(h).commit().await,
            HandleEnum::Inverse(h) => Box::new(h).commit().await,
        }
    }
}

#[async_trait]
pub trait TaskCommit<M: TaskMode>: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[async_trait]
impl TaskCommit<Forward> for ForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            ForwardHandle::AppCreate(h) => Box::new(h).commit().await,
            ForwardHandle::AppRemove(h) => Box::new(h).commit().await,
            ForwardHandle::AppModify(h) => Box::new(h).commit().await,
            ForwardHandle::Archive(h) => Box::new(h).commit().await,
            ForwardHandle::DirCopy(h) => Box::new(h).commit().await,
            ForwardHandle::DirMove(h) => Box::new(h).commit().await,
            ForwardHandle::DirDelete(h) => Box::new(h).commit().await,
            ForwardHandle::FileCopy(h) => Box::new(h).commit().await,
            ForwardHandle::PathShimAdd(h) => Box::new(h).commit().await,
            ForwardHandle::PathShimDelete(h) => Box::new(h).commit().await,
            ForwardHandle::RegistryCreate(h) => Box::new(h).commit().await,
            ForwardHandle::RegistryRemove(h) => Box::new(h).commit().await,
            ForwardHandle::ShortcutCreate(h) => Box::new(h).commit().await,
            ForwardHandle::ShortcutDelete(h) => Box::new(h).commit().await,
        }
    }
}

#[async_trait]
impl TaskCommit<Inverse> for InverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            InverseHandle::AppCreate(h) => Box::new(h).commit().await,
            InverseHandle::AppRemove(h) => Box::new(h).commit().await,
            InverseHandle::AppModify(h) => Box::new(h).commit().await,
            InverseHandle::ArchiveExtract(h) => Box::new(h).commit().await,
            InverseHandle::DirCopy(h) => Box::new(h).commit().await,
            InverseHandle::DirMove(h) => Box::new(h).commit().await,
            InverseHandle::DirDelete(h) => Box::new(h).commit().await,
            InverseHandle::FileCopy(h) => Box::new(h).commit().await,
            InverseHandle::PathShimAdd(h) => Box::new(h).commit().await,
            InverseHandle::PathShimDelete(h) => Box::new(h).commit().await,
            InverseHandle::RegistryCreate(h) => Box::new(h).commit().await,
            InverseHandle::RegistryRemove(h) => Box::new(h).commit().await,
            InverseHandle::ShortcutCreate(h) => Box::new(h).commit().await,
            InverseHandle::ShortcutDelete(h) => Box::new(h).commit().await,
        }
    }
}
