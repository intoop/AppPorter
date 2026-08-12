pub(crate) mod env_var;
pub(crate) mod fs;
pub(crate) mod path_shim;
pub(crate) mod reg;

use crate::{prelude::*, resource::impl_resource_enum};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename = "Resource")]
#[serde(rename_all = "camelCase")]
pub(crate) enum ResourceList {
    EnvVar(env_var::EnvVar),
    FsDir(fs::dir::Dir),
    FsFile(fs::file::File),
    FsLink(fs::link::Link),
    FsPart(fs::part::Part),
    PathShim(path_shim::PathShim),
    RegKey(reg::key::Key),
    RegValue(reg::value::Value),
    RegPart(reg::part::Part),
}

impl_resource_enum!(ResourceList {
    EnvVar,
    FsDir,
    FsFile,
    FsLink,
    FsPart,
    PathShim,
    RegKey,
    RegValue,
    RegPart,
});
