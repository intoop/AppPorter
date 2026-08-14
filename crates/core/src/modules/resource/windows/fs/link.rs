use crate::{
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::fs::ResPath},
    task::{Task, windows::fs},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Link {
    r#type: Type,
    path: ResPath,
    target: ResPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Type {
    SymlinkFile,
    SymlinkDir,
}

#[async_trait]
impl Kind for Link {
    async fn detect(self) -> Result<ExistingStates> {
        let path = self.path.resolve()?;
        let target = self.target.resolve()?;
        let Ok(metadata) = tokio::fs::symlink_metadata(&path).await else {
            return Ok(ExistingStates::Missing);
        };
        if !metadata.is_symlink() {
            return Ok(ExistingStates::Broken);
        }

        let Ok(resolved) = tokio::fs::canonicalize(&path).await else {
            return Ok(ExistingStates::Exact);
        };
        if tokio::fs::canonicalize(&target).await.ok() == Some(resolved) {
            Ok(ExistingStates::Exact)
        } else {
            Ok(ExistingStates::Modified)
        }
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        let path = self.path.resolve()?;
        let target = self.target.resolve()?;

        let create = Task::FsLinkCreate(fs::link::Create {
            r#type: self.r#type,
            path: path.clone(),
            target,
        });
        let delete = Task::FsLinkDelete(fs::link::Delete { path });

        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                ExpectedStates::Exact => Ok(Some(create)),
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(Some(create)),
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => Ok(Some(create)),
            },
        }
    }
}
