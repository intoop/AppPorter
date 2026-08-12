pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod link;
pub(crate) mod part;

use crate::prelude::*;
use std::{fmt::Debug, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResPath {
    root: PathRoot,
    rel: RelPath,
}

impl ResPath {
    pub(crate) fn resolve(&self) -> Result<PathBuf> {
        let base = match self.root {
            PathRoot::Home => dirs::home_dir(),
            PathRoot::Config => dirs::config_dir(),
            PathRoot::LocalData => dirs::data_local_dir(),
            PathRoot::RoamingData => dirs::data_dir(),
            PathRoot::Cache => dirs::cache_dir(),
            PathRoot::Temp => Some(std::env::temp_dir()),
            PathRoot::Programs => dirs::data_local_dir().map(|base| base.join("Programs")),
            PathRoot::UserBin => dirs::data_local_dir().map(|base| base.join("bin")),
            PathRoot::Desktop => dirs::desktop_dir(),
            PathRoot::StartMenu => {
                dirs::data_dir().map(|base| base.join(r"Microsoft\Windows\Start Menu\Programs"))
            }
            PathRoot::Autostart => dirs::data_dir().map(|base| {
                base.join(r"Microsoft\Windows\Start Menu\Programs")
                    .join("Startup")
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
    Programs,
    UserBin,
    Desktop,
    StartMenu,
    Autostart,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub(crate) struct RelPath(Vec<String>);
