pub(crate) mod archive;
pub(crate) mod fs;
pub(crate) mod path_shim;
pub(crate) mod reg;
pub(crate) mod shortcut;

use crate::{
    prelude::*,
    task::{impl_enum, impl_handle_enum},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {
    ArchiveExtract(archive::Extract),
    FsDirCopy(fs::dir::Copy),
    FsDirMove(fs::dir::Move),
    FsDirDelete(fs::dir::Delete),
    FsFileCopy(fs::file::Copy),
    FsFileDelete(fs::file::Delete),
    FsLinkCreate(fs::link::Create),
    FsLinkDelete(fs::link::Delete),
    PathShimAdd(path_shim::Add),
    PathShimDelete(path_shim::Delete),
    RegKeyCreate(reg::key::Create),
    RegKeyDelete(reg::key::Delete),
    RegValueSet(reg::value::Set),
    RegValueRemove(reg::value::Remove),
    ShortcutCreate(shortcut::Create),
    ShortcutDelete(shortcut::Delete),
}

impl_enum!(Task {
    ArchiveExtract,
    FsDirCopy,
    FsDirMove,
    FsDirDelete,
    FsFileCopy,
    FsFileDelete,
    FsLinkCreate,
    FsLinkDelete,
    PathShimAdd,
    PathShimDelete,
    RegKeyCreate,
    RegKeyDelete,
    RegValueSet,
    RegValueRemove,
    ShortcutCreate,
    ShortcutDelete,
});

#[derive(Debug)]
pub(crate) enum Handle {
    ArchiveExtract(Box<archive::ExtractHandle>),
    FsDirCopy(Box<fs::dir::CopyHandle>),
    FsDirMove(Box<fs::dir::MoveHandle>),
    FsDirDelete(Box<fs::dir::DeleteHandle>),
    FsFileCopy(Box<fs::file::CopyHandle>),
    FsFileDelete(Box<fs::file::DeleteHandle>),
    FsLinkCreate(Box<fs::link::CreateHandle>),
    FsLinkDelete(Box<fs::link::DeleteHandle>),
    PathShimAdd(Box<path_shim::AddHandle>),
    PathShimDelete(Box<path_shim::DeleteHandle>),
    RegKeyCreate(Box<reg::key::CreateHandle>),
    RegKeyDelete(Box<reg::key::DeleteHandle>),
    RegValueSet(Box<reg::value::SetHandle>),
    RegValueRemove(Box<reg::value::RemoveHandle>),
    ShortcutCreate(Box<shortcut::CreateHandle>),
    ShortcutDelete(Box<shortcut::DeleteHandle>),
}

impl_handle_enum!(Handle {
    ArchiveExtract,
    FsDirCopy,
    FsDirMove,
    FsDirDelete,
    FsFileCopy,
    FsFileDelete,
    FsLinkCreate,
    FsLinkDelete,
    PathShimAdd,
    PathShimDelete,
    RegKeyCreate,
    RegKeyDelete,
    RegValueSet,
    RegValueRemove,
    ShortcutCreate,
    ShortcutDelete,
});
