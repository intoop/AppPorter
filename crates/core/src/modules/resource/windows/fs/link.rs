use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::fs::ResPath},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Link {
    r#type: LinkType,
    path: ResPath,
    target: ResPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LinkType {
    Symlink,
    Hardlink,
    Junction,
}

#[async_trait]
impl Kind for Link {
    async fn detect(self) -> Result<ExistingStates> {
        let path = self.path.resolve()?;
        let target = self.target.resolve()?;
        let Ok(metadata) = tokio::fs::symlink_metadata(&path).await else {
            return Ok(ExistingStates::Missing);
        };

        match self.r#type {
            LinkType::Symlink | LinkType::Junction => {
                if !metadata.is_symlink() {
                    return Ok(ExistingStates::Broken);
                }
                let Ok(resolved) = tokio::fs::canonicalize(&path).await else {
                    return Ok(ExistingStates::Unchanged);
                };
                if tokio::fs::canonicalize(&target).await.ok() == Some(resolved) {
                    Ok(ExistingStates::Unchanged)
                } else {
                    Ok(ExistingStates::Modified)
                }
            }
            LinkType::Hardlink => {
                if !metadata.is_file() {
                    return Ok(ExistingStates::Broken);
                }
                match same_file::is_same_file(&path, &target) {
                    Ok(false) => Ok(ExistingStates::Modified),
                    _ => Ok(ExistingStates::Unchanged),
                }
            }
        }
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList> {
        Ok(todo!())
    }
}
