pub(crate) mod key;
pub(crate) mod value;

use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResPath {
    root: PathRoot,
    rel: RelPath,
}

impl ResPath {
    pub(crate) fn open(&self) -> Option<windows_registry::Key> {
        let (scope, path) = self.resolve();
        crate::task::windows::reg::key::open(scope, &path)
    }

    pub(crate) fn resolve(&self) -> (Scope, String) {
        let (scope, base) = match self.root {
            PathRoot::Uninstall { scope } => (
                scope,
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
        };

        let path = std::iter::once(base.to_owned())
            .chain(self.rel.0.iter().cloned())
            .collect::<Vec<_>>()
            .join(r"\");

        (scope, path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PathRoot {
    Uninstall { scope: Scope },
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub(crate) struct RelPath(Vec<String>);
