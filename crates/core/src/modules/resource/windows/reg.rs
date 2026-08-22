pub(crate) mod key;
pub(crate) mod value;

use crate::prelude::*;
use std::fmt::{self, Display};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResPath {
    root: PathRoot,
    rel: RelPath,
}

impl ResPath {
    #[must_use]
    pub(crate) fn new(root: PathRoot, rel: RelPath) -> Self {
        Self { root, rel }
    }

    #[must_use]
    pub(crate) fn resolve(&self) -> (Scope, String) {
        let (scope, base) = self.root.resolve();
        let path = std::iter::once(base)
            .chain(self.rel.0.iter().cloned())
            .collect::<Vec<_>>()
            .join(r"\");

        (scope, path)
    }

    #[must_use]
    pub(crate) fn join(&self, rel: &RelPath) -> Self {
        let mut segments = self.rel.0.clone();
        segments.extend_from_slice(&rel.0);
        Self {
            root: self.root.clone(),
            rel: RelPath(segments),
        }
    }

    pub(crate) fn open(&self) -> Option<windows_registry::Key> {
        let (scope, path) = self.resolve();
        crate::task::windows::reg::key::open(scope, &path)
    }
}

impl Display for ResPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (scope, path) = self.resolve();
        let hive = match scope {
            Scope::CurrentUser => "HKEY_CURRENT_USER",
            Scope::AllUsers => "HKEY_LOCAL_MACHINE",
        };
        write!(f, r"{hive}\{path}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PathRoot {
    Custom { scope: Scope, path: RelPath },
    Arp { scope: Scope },
    AppPaths { scope: Scope },
    Classes { scope: Scope },
    Autostart { scope: Scope },
}

impl PathRoot {
    #[must_use]
    pub(crate) fn resolve(&self) -> (Scope, String) {
        match self {
            Self::Custom { scope, path } => (*scope, path.to_string()),
            Self::Arp { scope } => (
                *scope,
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall".to_owned(),
            ),
            Self::AppPaths { scope } => (
                *scope,
                r"Software\Microsoft\Windows\CurrentVersion\App Paths".to_owned(),
            ),
            Self::Classes { scope } => (*scope, r"Software\Classes".to_owned()),
            Self::Autostart { scope } => (
                *scope,
                r"Software\Microsoft\Windows\CurrentVersion\Run".to_owned(),
            ),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
pub(crate) struct RelPath(Vec<String>);

impl RelPath {
    pub(crate) fn new<S: AsRef<str>>(segments: impl IntoIterator<Item = S>) -> Result<Self> {
        segments
            .into_iter()
            .map(|segment| {
                let segment = segment.as_ref();

                if segment.is_empty()
                    || segment.chars().count() > 255
                    || segment.contains(|char: char| char.is_control() || char == '\\')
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
    pub(crate) fn segments(&self) -> &[String] {
        &self.0
    }
}

impl<S: AsRef<str>, const N: usize> TryFrom<[S; N]> for RelPath {
    type Error = Error;

    fn try_from(value: [S; N]) -> Result<Self> {
        Self::new(value)
    }
}

impl TryFrom<&str> for RelPath {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self> {
        Self::new(value.split('\\'))
    }
}

impl Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join(r"\"))
    }
}
