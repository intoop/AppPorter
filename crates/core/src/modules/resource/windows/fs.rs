pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod link;

use crate::prelude::*;
use known_folders::{KnownFolder, get_known_folder_path};
use std::{fmt::Debug, path::PathBuf};

pub(crate) trait ReadSeek: std::io::Read + std::io::Seek {}
impl<T: std::io::Read + std::io::Seek> ReadSeek for T {}

pub(crate) trait Vfs: Send + Sync {
    fn list(&self) -> Result<Vec<Entry>>;
    fn open(&self, path: &RelPath) -> Result<Box<dyn std::io::Read>>;
    fn open_seek(&self, path: &RelPath) -> Result<Box<dyn ReadSeek>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    kind: Kind,
    path: RelPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    File,
    Dir,
    Symlink { target: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResPath {
    root: PathRoot,
    rel: RelPath,
}

impl ResPath {
    pub(crate) fn resolve(&self) -> Result<PathBuf> {
        let base = match self.root {
            PathRoot::Home => get_known_folder_path(KnownFolder::Profile),
            PathRoot::Config | PathRoot::RoamingData => {
                get_known_folder_path(KnownFolder::RoamingAppData)
            }
            PathRoot::LocalData | PathRoot::Cache => {
                get_known_folder_path(KnownFolder::LocalAppData)
            }
            PathRoot::Temp => Some(std::env::temp_dir()),
            PathRoot::Programs { scope } => match scope {
                Scope::CurrentUser => get_known_folder_path(KnownFolder::LocalAppData)
                    .map(|base| base.join("Programs")),
                Scope::AllUsers => get_known_folder_path(KnownFolder::ProgramFiles),
            },
            PathRoot::UserBin => {
                get_known_folder_path(KnownFolder::LocalAppData).map(|base| base.join("bin"))
            }
            PathRoot::Desktop => get_known_folder_path(KnownFolder::Desktop),
            PathRoot::StartMenu { scope } => get_known_folder_path(match scope {
                Scope::CurrentUser => KnownFolder::Programs,
                Scope::AllUsers => KnownFolder::CommonPrograms,
            }),
            PathRoot::Autostart { scope } => get_known_folder_path(match scope {
                Scope::CurrentUser => KnownFolder::Startup,
                Scope::AllUsers => KnownFolder::CommonStartup,
            }),
        }
        .ok_or_else(|| std::io::Error::other("failed to locate base directory"))?;

        Ok(self
            .rel
            .0
            .iter()
            .fold(base, |path, segment| path.join(segment)))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PathRoot {
    Home,
    Config,
    LocalData,
    RoamingData,
    Cache,
    Temp,
    Programs { scope: Scope },
    UserBin,
    Desktop,
    StartMenu { scope: Scope },
    Autostart { scope: Scope },
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub(crate) struct RelPath(Vec<String>);
