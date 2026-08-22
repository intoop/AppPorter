pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod link;

use crate::prelude::*;
use known_folders::{KnownFolder, get_known_folder_path};
use std::{
    fmt::{self, Display},
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResPath {
    root: PathRoot,
    rel: RelPath,
}

impl ResPath {
    #[must_use]
    pub fn new(root: PathRoot, rel: RelPath) -> Self {
        Self { root, rel }
    }

    pub fn resolve(&self) -> Result<PathBuf> {
        let mut path = self.root.resolve()?;
        path.extend(&self.rel.0);
        Ok(path)
    }

    #[must_use]
    pub fn join(&self, rel: &RelPath) -> Self {
        let mut segments = self.rel.0.clone();
        segments.extend_from_slice(&rel.0);
        Self {
            root: self.root.clone(),
            rel: RelPath(segments),
        }
    }
}

impl Display for ResPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.resolve().map_err(|_| fmt::Error)?;
        Display::fmt(&path.display(), f)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PathRoot {
    Custom(PathBuf),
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

impl PathRoot {
    pub fn resolve(&self) -> Result<PathBuf> {
        match self {
            Self::Custom(path) => Some(path.clone()),
            Self::Home => get_known_folder_path(KnownFolder::Profile),
            Self::Config | Self::RoamingData => get_known_folder_path(KnownFolder::RoamingAppData),
            Self::LocalData | Self::Cache => get_known_folder_path(KnownFolder::LocalAppData),
            Self::Temp => Some(std::env::temp_dir()),
            Self::Programs { scope } => match scope {
                Scope::CurrentUser => get_known_folder_path(KnownFolder::LocalAppData)
                    .map(|base| base.join("Programs")),
                Scope::AllUsers => get_known_folder_path(KnownFolder::ProgramFiles),
            },
            Self::UserBin => {
                get_known_folder_path(KnownFolder::LocalAppData).map(|base| base.join("bin"))
            }
            Self::Desktop => get_known_folder_path(KnownFolder::Desktop),
            Self::StartMenu { scope } => get_known_folder_path(match scope {
                Scope::CurrentUser => KnownFolder::Programs,
                Scope::AllUsers => KnownFolder::CommonPrograms,
            }),
            Self::Autostart { scope } => get_known_folder_path(match scope {
                Scope::CurrentUser => KnownFolder::Startup,
                Scope::AllUsers => KnownFolder::CommonStartup,
            }),
        }
        .code(Error::GetKnownFolderPathFailed)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
pub struct RelPath(Vec<String>);

impl RelPath {
    pub fn new<S: AsRef<str>>(segments: impl IntoIterator<Item = S>) -> Result<Self> {
        segments
            .into_iter()
            .map(|segment| {
                let segment = segment.as_ref();
                let stem = segment
                    .split_once('.')
                    .map_or(segment, |(stem, _)| stem)
                    .trim_end()
                    .to_ascii_uppercase();

                if segment.is_empty()
                    || segment.ends_with(['.', ' '])
                    || segment.contains(|char: char| {
                        char.is_control()
                            || matches!(char, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                    })
                    || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                    || matches!(
                        stem.as_bytes(),
                        [b'C', b'O', b'M', digit] | [b'L', b'P', b'T', digit]
                            if digit.is_ascii_digit() && *digit != b'0'
                    )
                {
                    Err(Error::UnsupportedInputValue)
                } else {
                    Ok(segment.to_owned())
                }
            })
            .collect::<Result<_>>()
            .map(Self)
    }

    #[must_use]
    pub fn segments(&self) -> &[String] {
        &self.0
    }
}

impl<S: AsRef<str>, const N: usize> TryFrom<[S; N]> for RelPath {
    type Error = Error;

    fn try_from(value: [S; N]) -> Result<Self> {
        Self::new(value)
    }
}

impl TryFrom<&Path> for RelPath {
    type Error = Error;

    fn try_from(value: &Path) -> Result<Self> {
        value
            .components()
            .map(|component| match component {
                Component::Normal(segment) => segment.to_str().code(Error::UnsupportedInputValue),
                _ => Err(Error::UnsupportedInputValue),
            })
            .collect::<Result<Vec<_>>>()
            .and_then(Self::new)
    }
}

impl Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("/"))
    }
}
