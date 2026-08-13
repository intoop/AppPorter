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
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {
    #[serde(skip)]
    Noop(NoopTask),
    ArchiveExtract(archive::Extract),
    FsDirCopy(fs::dir::Copy),
    FsDirMove(fs::dir::Move),
    FsDirDelete(fs::dir::Delete),
    FsFileCopy(fs::file::Copy),
    PathShimAdd(path_shim::Add),
    PathShimDelete(path_shim::Delete),
    RegValueCreate(reg::value::Create),
    RegValueRemove(reg::value::Remove),
    ShortcutCreate(shortcut::Create),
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
