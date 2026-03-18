pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use std::fmt::Debug;

use archive::Archive;
use async_trait::async_trait;
use dir::Dir;
use file::File;
use path_shim::PathShim;
use registry::Registry;
use shortcut::Shortcut;

use super::progress;
use crate::prelude::*;

pub(crate) trait Mode: Send + Sync + Debug {
    type Flip: Mode;
    type Handle: Debug;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub(crate) struct Forward;
impl Mode for Forward {
    type Flip = Inverse;
    type Handle = HandleForwardEnum;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub(crate) struct Inverse;
impl Mode for Inverse {
    type Flip = Forward;
    type Handle = HandleInverseEnum;
}

pub(crate) trait Category<M: Mode>: Send + Sync + Debug {
    fn resolve(self) -> Box<dyn Task<M>>;
}

#[async_trait]
pub(crate) trait Task<M: Mode>: Send + Sync + Debug {
    fn progress(&self) -> bool;
    async fn get_rollback_task(&self) -> Result<CategoryEnum<M::Flip>>;
    async fn prepare(&self) -> Result<Handle<M>>;
}

#[async_trait]
impl Task<Forward> for CategoryEnum<Forward> {
    fn progress(&self) -> bool {
        self.clone().resolve().progress()
    }
    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        self.clone().resolve().get_rollback_task().await
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        self.clone().resolve().prepare().await
    }
}

#[async_trait]
impl Task<Inverse> for CategoryEnum<Inverse> {
    fn progress(&self) -> bool {
        self.clone().resolve().progress()
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        self.clone().resolve().get_rollback_task().await
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        self.clone().resolve().prepare().await
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(untagged)]
pub(crate) enum CategoryEnum<M: Mode> {
    Archive(Archive<M>),
    Dir(Dir<M>),
    File(File<M>),
    PathShim(PathShim<M>),
    Registry(Registry<M>),
    Shortcut(Shortcut<M>),
}

impl CategoryEnum<Forward> {
    pub(crate) fn resolve(self) -> Box<dyn Task<Forward>> {
        match self {
            CategoryEnum::Archive(task) => task.resolve(),
            CategoryEnum::Dir(task) => task.resolve(),
            CategoryEnum::File(task) => task.resolve(),
            CategoryEnum::PathShim(task) => task.resolve(),
            CategoryEnum::Registry(task) => task.resolve(),
            CategoryEnum::Shortcut(task) => task.resolve(),
        }
    }
}

impl CategoryEnum<Inverse> {
    pub(crate) fn resolve(self) -> Box<dyn Task<Inverse>> {
        match self {
            CategoryEnum::Archive(task) => task.resolve(),
            CategoryEnum::Dir(task) => task.resolve(),
            CategoryEnum::File(task) => task.resolve(),
            CategoryEnum::PathShim(task) => task.resolve(),
            CategoryEnum::Registry(task) => task.resolve(),
            CategoryEnum::Shortcut(task) => task.resolve(),
        }
    }
}

impl<M: Mode> From<Archive<M>> for CategoryEnum<M> {
    fn from(t: Archive<M>) -> Self {
        CategoryEnum::Archive(t)
    }
}

impl<M: Mode> From<Dir<M>> for CategoryEnum<M> {
    fn from(t: Dir<M>) -> Self {
        CategoryEnum::Dir(t)
    }
}

impl<M: Mode> From<File<M>> for CategoryEnum<M> {
    fn from(t: File<M>) -> Self {
        CategoryEnum::File(t)
    }
}

impl<M: Mode> From<PathShim<M>> for CategoryEnum<M> {
    fn from(t: PathShim<M>) -> Self {
        CategoryEnum::PathShim(t)
    }
}

impl<M: Mode> From<Registry<M>> for CategoryEnum<M> {
    fn from(t: Registry<M>) -> Self {
        CategoryEnum::Registry(t)
    }
}

impl<M: Mode> From<Shortcut<M>> for CategoryEnum<M> {
    fn from(t: Shortcut<M>) -> Self {
        CategoryEnum::Shortcut(t)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TaskEnum {
    Forward(CategoryEnum<Forward>),
    Inverse(CategoryEnum<Inverse>),
}

impl TaskEnum {
    pub(crate) async fn prepare(self) -> Result<HandleEnum> {
        Ok(match self {
            TaskEnum::Forward(task) => HandleEnum::Forward(task.resolve().prepare().await?),
            TaskEnum::Inverse(task) => HandleEnum::Inverse(task.resolve().prepare().await?),
        })
    }
}

impl From<CategoryEnum<Forward>> for TaskEnum {
    fn from(task: CategoryEnum<Forward>) -> Self {
        TaskEnum::Forward(task)
    }
}

impl From<CategoryEnum<Inverse>> for TaskEnum {
    fn from(task: CategoryEnum<Inverse>) -> Self {
        TaskEnum::Inverse(task)
    }
}

#[async_trait]
pub(crate) trait TaskCommit<M: Mode>: Send + Sync + Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[async_trait]
impl TaskCommit<Forward> for HandleForwardEnum {
    async fn commit(self: Box<Self>) -> Result<()> {
        (*self).resolve().commit().await
    }
}

#[async_trait]
impl TaskCommit<Inverse> for HandleInverseEnum {
    async fn commit(self: Box<Self>) -> Result<()> {
        (*self).resolve().commit().await
    }
}

pub(crate) type Handle<M> = <M as Mode>::Handle;

#[derive(Debug)]
pub(crate) enum HandleForwardEnum {
    ArchiveExtract(archive::ExtractForwardHandle),
    DirCopy(dir::CopyForwardHandle),
    DirMove(dir::MoveForwardHandle),
    DirDelete(dir::DeleteForwardHandle),
    FileCopy(file::CopyForwardHandle),
    PathShimAdd(path_shim::AddForwardHandle),
    PathShimDelete(path_shim::DeleteForwardHandle),
    RegistryCreate(registry::CreateForwardHandle),
    RegistryRemove(registry::RemoveForwardHandle),
    ShortcutCreate(Box<shortcut::CreateForwardHandle>),
    ShortcutDelete(shortcut::DeleteForwardHandle),
}

#[derive(Debug)]
pub(crate) enum HandleInverseEnum {
    ArchiveExtract(archive::ExtractInverseHandle),
    DirCopy(dir::CopyInverseHandle),
    DirMove(dir::MoveInverseHandle),
    DirDelete(dir::DeleteInverseHandle),
    FileCopy(file::CopyInverseHandle),
    PathShimAdd(path_shim::AddInverseHandle),
    PathShimDelete(path_shim::DeleteInverseHandle),
    RegistryCreate(registry::CreateInverseHandle),
    RegistryRemove(registry::RemoveInverseHandle),
    ShortcutCreate(shortcut::CreateInverseHandle),
    ShortcutDelete(shortcut::DeleteInverseHandle),
}

impl HandleForwardEnum {
    pub(crate) fn resolve(self) -> Box<dyn TaskCommit<Forward>> {
        match self {
            HandleForwardEnum::ArchiveExtract(h) => Box::new(h),
            HandleForwardEnum::DirCopy(h) => Box::new(h),
            HandleForwardEnum::DirMove(h) => Box::new(h),
            HandleForwardEnum::DirDelete(h) => Box::new(h),
            HandleForwardEnum::FileCopy(h) => Box::new(h),
            HandleForwardEnum::PathShimAdd(h) => Box::new(h),
            HandleForwardEnum::PathShimDelete(h) => Box::new(h),
            HandleForwardEnum::RegistryCreate(h) => Box::new(h),
            HandleForwardEnum::RegistryRemove(h) => Box::new(h),
            HandleForwardEnum::ShortcutCreate(h) => h,
            HandleForwardEnum::ShortcutDelete(h) => Box::new(h),
        }
    }
}

impl HandleInverseEnum {
    pub(crate) fn resolve(self) -> Box<dyn TaskCommit<Inverse>> {
        match self {
            HandleInverseEnum::ArchiveExtract(h) => Box::new(h),
            HandleInverseEnum::DirCopy(h) => Box::new(h),
            HandleInverseEnum::DirMove(h) => Box::new(h),
            HandleInverseEnum::DirDelete(h) => Box::new(h),
            HandleInverseEnum::FileCopy(h) => Box::new(h),
            HandleInverseEnum::PathShimAdd(h) => Box::new(h),
            HandleInverseEnum::PathShimDelete(h) => Box::new(h),
            HandleInverseEnum::RegistryCreate(h) => Box::new(h),
            HandleInverseEnum::RegistryRemove(h) => Box::new(h),
            HandleInverseEnum::ShortcutCreate(h) => Box::new(h),
            HandleInverseEnum::ShortcutDelete(h) => Box::new(h),
        }
    }
}

#[derive(Debug)]
pub(crate) enum HandleEnum {
    Forward(HandleForwardEnum),
    Inverse(HandleInverseEnum),
}

impl HandleEnum {
    pub(crate) async fn commit(self) -> Result<()> {
        match self {
            HandleEnum::Forward(h) => h.resolve().commit().await,
            HandleEnum::Inverse(h) => h.resolve().commit().await,
        }
    }
}
