pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use archive::Archive;
use async_trait::async_trait;
use dir::Dir;
use file::File;
use path_shim::PathShim;
use registry::Registry;
use shortcut::Shortcut;

use super::progress;
use crate::prelude::*;

pub(crate) trait TaskMode {
    type Flip: TaskMode;
    type Handle: std::fmt::Debug;
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub(crate) struct Forward;
impl TaskMode for Forward {
    type Flip = Inverse;
    type Handle = ForwardHandle;
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub(crate) struct Inverse;
impl TaskMode for Inverse {
    type Flip = Forward;
    type Handle = InverseHandle;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(untagged)]
pub(crate) enum Task<M: TaskMode> {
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

pub(crate) trait TaskCategory<M: TaskMode> {
    fn resolve(self) -> Box<dyn TaskTrait<M> + Send>;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TaskEnum {
    Forward(Task<Forward>),
    Inverse(Task<Inverse>),
}

impl TaskEnum {
    pub(crate) async fn prepare(self) -> Result<HandleEnum> {
        Ok(match self {
            TaskEnum::Forward(task) => HandleEnum::Forward(task.resolve().prepare().await?),
            TaskEnum::Inverse(task) => HandleEnum::Inverse(task.resolve().prepare().await?),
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
pub(crate) trait TaskTrait<M: TaskMode> {
    fn progress(&self) -> bool;
    async fn get_rollback_task(&self) -> Result<Task<M::Flip>>;
    async fn prepare(&self) -> Result<TaskHandle<M>>;
}

#[async_trait]
impl TaskTrait<Forward> for Task<Forward> {
    fn progress(&self) -> bool {
        self.clone().resolve().progress()
    }
    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        self.clone().resolve().get_rollback_task().await
    }

    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        self.clone().resolve().prepare().await
    }
}

#[async_trait]
impl TaskTrait<Inverse> for Task<Inverse> {
    fn progress(&self) -> bool {
        self.clone().resolve().progress()
    }

    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        self.clone().resolve().get_rollback_task().await
    }

    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        self.clone().resolve().prepare().await
    }
}

impl Task<Forward> {
    pub(crate) fn resolve(self) -> Box<dyn TaskTrait<Forward> + Send> {
        match self {
            Task::Archive(task) => task.resolve(),
            Task::Dir(task) => task.resolve(),
            Task::File(task) => task.resolve(),
            Task::PathShim(task) => task.resolve(),
            Task::Registry(task) => task.resolve(),
            Task::Shortcut(task) => task.resolve(),
        }
    }
}

impl Task<Inverse> {
    pub(crate) fn resolve(self) -> Box<dyn TaskTrait<Inverse> + Send> {
        match self {
            Task::Archive(task) => task.resolve(),
            Task::Dir(task) => task.resolve(),
            Task::File(task) => task.resolve(),
            Task::PathShim(task) => task.resolve(),
            Task::Registry(task) => task.resolve(),
            Task::Shortcut(task) => task.resolve(),
        }
    }
}

#[derive(Debug)]
pub(crate) enum ForwardHandle {
    ArchiveExtract(archive::ArchiveExtractForwardHandle),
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
pub(crate) enum InverseHandle {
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

pub(crate) type TaskHandle<M> = <M as TaskMode>::Handle;

#[derive(Debug)]
pub(crate) enum HandleEnum {
    Forward(ForwardHandle),
    Inverse(InverseHandle),
}

impl HandleEnum {
    pub(crate) async fn commit(self) -> Result<()> {
        match self {
            HandleEnum::Forward(h) => h.resolve().commit().await,
            HandleEnum::Inverse(h) => h.resolve().commit().await,
        }
    }
}

impl ForwardHandle {
    pub(crate) fn resolve(self) -> Box<dyn TaskCommit<Forward> + Send> {
        match self {
            ForwardHandle::ArchiveExtract(h) => Box::new(h),
            ForwardHandle::DirCopy(h) => Box::new(h),
            ForwardHandle::DirMove(h) => Box::new(h),
            ForwardHandle::DirDelete(h) => Box::new(h),
            ForwardHandle::FileCopy(h) => Box::new(h),
            ForwardHandle::PathShimAdd(h) => Box::new(h),
            ForwardHandle::PathShimDelete(h) => Box::new(h),
            ForwardHandle::RegistryCreate(h) => Box::new(h),
            ForwardHandle::RegistryRemove(h) => Box::new(h),
            ForwardHandle::ShortcutCreate(h) => h,
            ForwardHandle::ShortcutDelete(h) => Box::new(h),
        }
    }
}

impl InverseHandle {
    pub(crate) fn resolve(self) -> Box<dyn TaskCommit<Inverse> + Send> {
        match self {
            InverseHandle::ArchiveExtract(h) => Box::new(h),
            InverseHandle::DirCopy(h) => Box::new(h),
            InverseHandle::DirMove(h) => Box::new(h),
            InverseHandle::DirDelete(h) => Box::new(h),
            InverseHandle::FileCopy(h) => Box::new(h),
            InverseHandle::PathShimAdd(h) => Box::new(h),
            InverseHandle::PathShimDelete(h) => Box::new(h),
            InverseHandle::RegistryCreate(h) => Box::new(h),
            InverseHandle::RegistryRemove(h) => Box::new(h),
            InverseHandle::ShortcutCreate(h) => Box::new(h),
            InverseHandle::ShortcutDelete(h) => Box::new(h),
        }
    }
}

#[async_trait]
pub(crate) trait TaskCommit<M: TaskMode>: Send + std::fmt::Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[async_trait]
impl TaskCommit<Forward> for ForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        (*self).resolve().commit().await
    }
}

#[async_trait]
impl TaskCommit<Inverse> for InverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        (*self).resolve().commit().await
    }
}
