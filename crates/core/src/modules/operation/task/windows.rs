pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use crate::{
    operation::task::{NoopHandle, NoopTask, impl_handle_enum, impl_task_enum},
    prelude::*,
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename = "Task")]
#[serde(rename_all = "camelCase")]
pub(crate) enum TaskList {
    #[serde(skip)]
    Noop(NoopTask),
    #[serde(rename = "archive.extract")]
    ArchiveExtract(archive::Extract),
    #[serde(rename = "dir.copy")]
    DirCopy(dir::Copy),
    #[serde(rename = "dir.move")]
    DirMove(dir::Move),
    #[serde(rename = "dir.delete")]
    DirDelete(dir::Delete),
    #[serde(rename = "file.copy")]
    FileCopy(file::Copy),
    #[serde(rename = "pathShim.add")]
    PathShimAdd(path_shim::Add),
    #[serde(rename = "pathShim.delete")]
    PathShimDelete(path_shim::Delete),
    #[serde(rename = "registry.create")]
    RegistryCreate(registry::Create),
    #[serde(rename = "registry.remove")]
    RegistryRemove(registry::Remove),
    #[serde(rename = "shortcut.create")]
    ShortcutCreate(shortcut::Create),
    #[serde(rename = "shortcut.delete")]
    ShortcutDelete(shortcut::Delete),
}

impl_task_enum!(TaskList {
    Noop,
    ArchiveExtract,
    DirCopy,
    DirMove,
    DirDelete,
    FileCopy,
    PathShimAdd,
    PathShimDelete,
    RegistryCreate,
    RegistryRemove,
    ShortcutCreate,
    ShortcutDelete,
});

#[derive(Debug)]
pub(crate) enum HandleList {
    Noop(Box<NoopHandle>),
    ArchiveExtract(Box<archive::ExtractHandle>),
    DirCopy(Box<dir::CopyHandle>),
    DirMove(Box<dir::MoveHandle>),
    DirDelete(Box<dir::DeleteHandle>),
    FileCopy(Box<file::CopyHandle>),
    PathShimAdd(Box<path_shim::AddHandle>),
    PathShimDelete(Box<path_shim::DeleteHandle>),
    RegistryCreate(Box<registry::CreateHandle>),
    RegistryRemove(Box<registry::RemoveHandle>),
    ShortcutCreate(Box<shortcut::CreateHandle>),
    ShortcutDelete(Box<shortcut::DeleteHandle>),
}

impl_handle_enum!(HandleList {
    Noop,
    ArchiveExtract,
    DirCopy,
    DirMove,
    DirDelete,
    FileCopy,
    PathShimAdd,
    PathShimDelete,
    RegistryCreate,
    RegistryRemove,
    ShortcutCreate,
    ShortcutDelete,
});
