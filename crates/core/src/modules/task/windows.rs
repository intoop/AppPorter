pub(crate) mod fs;
pub(crate) mod path_shim;
pub(crate) mod reg;

use crate::{
    prelude::*,
    task::{impl_enum, impl_handle_enum},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {
    FsDirCreate(fs::dir::Create),
    FsDirProduce(fs::dir::Produce),
    FsDirCopy(fs::dir::Copy),
    FsDirMove(fs::dir::Move),
    FsDirDelete(fs::dir::Delete),
    FsFileCopy(fs::file::Copy),
    FsFileProduce(fs::file::Produce),
    FsFileDelete(fs::file::Delete),
    FsLinkCreate(fs::link::Create),
    FsLinkDelete(fs::link::Delete),
    PathShimAdd(path_shim::Add),
    PathShimDelete(path_shim::Delete),
    RegKeyCreate(reg::key::Create),
    RegKeyDelete(reg::key::Delete),
    RegValueSet(reg::value::Set),
    RegValueRemove(reg::value::Remove),
}

impl_enum!(Task {
    FsDirCreate,
    FsDirProduce,
    FsDirCopy,
    FsDirMove,
    FsDirDelete,
    FsFileCopy,
    FsFileProduce,
    FsFileDelete,
    FsLinkCreate,
    FsLinkDelete,
    PathShimAdd,
    PathShimDelete,
    RegKeyCreate,
    RegKeyDelete,
    RegValueSet,
    RegValueRemove,
});

#[derive(Debug)]
pub(crate) enum Handle {
    FsDirCreate(Box<fs::dir::CreateHandle>),
    FsDirProduce(Box<fs::dir::ProduceHandle>),
    FsDirCopy(Box<fs::dir::CopyHandle>),
    FsDirMove(Box<fs::dir::MoveHandle>),
    FsDirDelete(Box<fs::dir::DeleteHandle>),
    FsFileCopy(Box<fs::file::CopyHandle>),
    FsFileProduce(Box<fs::file::ProduceHandle>),
    FsFileDelete(Box<fs::file::DeleteHandle>),
    FsLinkCreate(Box<fs::link::CreateHandle>),
    FsLinkDelete(Box<fs::link::DeleteHandle>),
    PathShimAdd(Box<path_shim::AddHandle>),
    PathShimDelete(Box<path_shim::DeleteHandle>),
    RegKeyCreate(Box<reg::key::CreateHandle>),
    RegKeyDelete(Box<reg::key::DeleteHandle>),
    RegValueSet(Box<reg::value::SetHandle>),
    RegValueRemove(Box<reg::value::RemoveHandle>),
}

impl_handle_enum!(Handle {
    FsDirCreate,
    FsDirProduce,
    FsDirCopy,
    FsDirMove,
    FsDirDelete,
    FsFileCopy,
    FsFileProduce,
    FsFileDelete,
    FsLinkCreate,
    FsLinkDelete,
    PathShimAdd,
    PathShimDelete,
    RegKeyCreate,
    RegKeyDelete,
    RegValueSet,
    RegValueRemove,
});
