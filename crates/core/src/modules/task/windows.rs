pub(crate) mod archive;
pub(crate) mod fs;
pub(crate) mod path_shim;
pub(crate) mod reg;
pub(crate) mod shortcut;

use crate::{
    prelude::*,
    task::{NoopHandle, NoopTask, impl_enum, impl_handle_enum},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename = "Task")]
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {
    #[serde(skip)]
    Noop(NoopTask),
    #[serde(rename = "archive.extract")]
    ArchiveExtract(archive::Extract),
    #[serde(rename = "dir.copy")]
    FsDirCopy(fs::dir::Copy),
    #[serde(rename = "dir.move")]
    FsDirMove(fs::dir::Move),
    #[serde(rename = "dir.delete")]
    FsDirDelete(fs::dir::Delete),
    #[serde(rename = "file.copy")]
    FsFileCopy(fs::file::Copy),
    #[serde(rename = "pathShim.add")]
    PathShimAdd(path_shim::Add),
    #[serde(rename = "pathShim.delete")]
    PathShimDelete(path_shim::Delete),
    #[serde(rename = "registry.create")]
    RegValueCreate(reg::value::Create),
    #[serde(rename = "registry.remove")]
    RegValueRemove(reg::value::Remove),
    #[serde(rename = "shortcut.create")]
    ShortcutCreate(shortcut::Create),
    #[serde(rename = "shortcut.delete")]
    ShortcutDelete(shortcut::Delete),
}

impl_enum!(Task {
    Noop,
    ArchiveExtract,
    FsDirCopy,
    FsDirMove,
    FsDirDelete,
    FsFileCopy,
    PathShimAdd,
    PathShimDelete,
    RegValueCreate,
    RegValueRemove,
    ShortcutCreate,
    ShortcutDelete,
});

#[derive(Debug)]
pub(crate) enum Handle {
    Noop(Box<NoopHandle>),
    ArchiveExtract(Box<archive::ExtractHandle>),
    FsDirCopy(Box<fs::dir::CopyHandle>),
    FsDirMove(Box<fs::dir::MoveHandle>),
    FsDirDelete(Box<fs::dir::DeleteHandle>),
    FsFileCopy(Box<fs::file::CopyHandle>),
    PathShimAdd(Box<path_shim::AddHandle>),
    PathShimDelete(Box<path_shim::DeleteHandle>),
    RegValueCreate(Box<reg::value::CreateHandle>),
    RegValueRemove(Box<reg::value::RemoveHandle>),
    ShortcutCreate(Box<shortcut::CreateHandle>),
    ShortcutDelete(Box<shortcut::DeleteHandle>),
}

impl_handle_enum!(Handle {
    Noop,
    ArchiveExtract,
    FsDirCopy,
    FsDirMove,
    FsDirDelete,
    FsFileCopy,
    PathShimAdd,
    PathShimDelete,
    RegValueCreate,
    RegValueRemove,
    ShortcutCreate,
    ShortcutDelete,
});
