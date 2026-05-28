pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use crate::{
    prelude::*,
    transaction::tasks::{NoopHandle, NoopTask, impl_handle_list, impl_task_list},
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename = "Task")]
#[serde(rename_all = "camelCase")]
pub(crate) enum TaskList {
    #[serde(skip)]
    Noop(NoopTask),
    #[serde(rename = "archive.extract")]
    ArchiveExtract(archive::Extract),
    #[serde(skip)]
    ArchiveExtractInverse(archive::ExtractInverse),
    #[serde(rename = "dir.copy")]
    DirCopy(dir::Copy),
    #[serde(skip)]
    DirCopyInverse(dir::CopyInverse),
    #[serde(rename = "dir.move")]
    DirMove(dir::Move),
    #[serde(skip)]
    DirMoveInverse(dir::MoveInverse),
    #[serde(rename = "dir.delete")]
    DirDelete(dir::Delete),
    #[serde(skip)]
    DirDeleteInverse(dir::DeleteInverse),
    #[serde(rename = "file.copy")]
    FileCopy(file::Copy),
    #[serde(skip)]
    FileCopyInverse(file::CopyInverse),
    #[serde(rename = "pathShim.add")]
    PathShimAdd(path_shim::Add),
    #[serde(skip)]
    PathShimAddInverse(path_shim::AddInverse),
    #[serde(rename = "pathShim.delete")]
    PathShimDelete(path_shim::Delete),
    #[serde(skip)]
    PathShimDeleteInverse(path_shim::DeleteInverse),
    #[serde(rename = "registry.create")]
    RegistryCreate(registry::Create),
    #[serde(skip)]
    RegistryCreateInverse(registry::CreateInverse),
    #[serde(rename = "registry.remove")]
    RegistryRemove(registry::Remove),
    #[serde(skip)]
    RegistryRemoveInverse(registry::RemoveInverse),
    #[serde(rename = "shortcut.create")]
    ShortcutCreate(shortcut::Create),
    #[serde(skip)]
    ShortcutCreateInverse(shortcut::CreateInverse),
    #[serde(rename = "shortcut.delete")]
    ShortcutDelete(shortcut::Delete),
    #[serde(skip)]
    ShortcutDeleteInverse(shortcut::DeleteInverse),
}

impl_task_list! {
    TaskList {
        Noop,
        ArchiveExtract,
        ArchiveExtractInverse,
        DirCopy,
        DirCopyInverse,
        DirMove,
        DirMoveInverse,
        DirDelete,
        DirDeleteInverse,
        FileCopy,
        FileCopyInverse,
        PathShimAdd,
        PathShimAddInverse,
        PathShimDelete,
        PathShimDeleteInverse,
        RegistryCreate,
        RegistryCreateInverse,
        RegistryRemove,
        RegistryRemoveInverse,
        ShortcutCreate,
        ShortcutCreateInverse,
        ShortcutDelete,
        ShortcutDeleteInverse,
    }
}

#[derive(Debug)]
pub(crate) enum HandleList {
    Noop(Box<NoopHandle>),
    ArchiveExtract(Box<archive::ExtractHandle>),
    ArchiveExtractInverse(Box<archive::ExtractInverseHandle>),
    DirCopy(Box<dir::CopyHandle>),
    DirCopyInverse(Box<dir::CopyInverseHandle>),
    DirMove(Box<dir::MoveHandle>),
    DirMoveInverse(Box<dir::MoveInverseHandle>),
    DirDelete(Box<dir::DeleteHandle>),
    DirDeleteInverse(Box<dir::DeleteInverseHandle>),
    FileCopy(Box<file::CopyHandle>),
    FileCopyInverse(Box<file::CopyInverseHandle>),
    PathShimAdd(Box<path_shim::AddHandle>),
    PathShimAddInverse(Box<path_shim::AddInverseHandle>),
    PathShimDelete(Box<path_shim::DeleteHandle>),
    PathShimDeleteInverse(Box<path_shim::DeleteInverseHandle>),
    RegistryCreate(Box<registry::CreateHandle>),
    RegistryCreateInverse(Box<registry::CreateInverseHandle>),
    RegistryRemove(Box<registry::RemoveHandle>),
    RegistryRemoveInverse(Box<registry::RemoveInverseHandle>),
    ShortcutCreate(Box<shortcut::CreateHandle>),
    ShortcutCreateInverse(Box<shortcut::CreateInverseHandle>),
    ShortcutDelete(Box<shortcut::DeleteHandle>),
    ShortcutDeleteInverse(Box<shortcut::DeleteInverseHandle>),
}

impl_handle_list! {
    HandleList {
        Noop,
        ArchiveExtract,
        ArchiveExtractInverse,
        DirCopy,
        DirCopyInverse,
        DirMove,
        DirMoveInverse,
        DirDelete,
        DirDeleteInverse,
        FileCopy,
        FileCopyInverse,
        PathShimAdd,
        PathShimAddInverse,
        PathShimDelete,
        PathShimDeleteInverse,
        RegistryCreate,
        RegistryCreateInverse,
        RegistryRemove,
        RegistryRemoveInverse,
        ShortcutCreate,
        ShortcutCreateInverse,
        ShortcutDelete,
        ShortcutDeleteInverse,
    }
}
