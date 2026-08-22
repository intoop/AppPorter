use crate::{
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::fs::{RelPath, ResPath, file::Content},
    },
    task::{Task, windows::fs},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Dir {
    pub(crate) path: ResPath,
    pub(crate) entries: Vec<Entry>,
    pub(crate) content: Option<Content>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    pub(crate) kind: EntryKind,
    pub(crate) path: RelPath,
    pub(crate) size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum EntryKind {
    File,
    Dir,
    Symlink { target: String },
}

#[async_trait]
impl Kind for Dir {
    async fn detect(self) -> Result<ExistingStates> {
        let path = self.path.resolve()?;
        let Ok(metadata) = tokio::fs::metadata(&path).await else {
            return Ok(ExistingStates::Missing);
        };
        if !metadata.is_dir() {
            return Ok(ExistingStates::Broken);
        }

        for entry in self.entries {
            let entry_path = entry
                .path
                .segments()
                .iter()
                .fold(path.clone(), |base, segment| base.join(segment));
            let Ok(metadata) = tokio::fs::metadata(&entry_path).await else {
                return Ok(ExistingStates::Modified);
            };
            if entry.size.is_some_and(|size| metadata.len() != size) {
                return Ok(ExistingStates::Modified);
            }
        }

        Ok(ExistingStates::Exact)
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        let path = self.path.resolve()?;

        let produce = if self.content.is_some() {
            Task::FsDirProduce(fs::dir::Produce {
                content: self.content,
                path: path.clone(),
            })
        } else {
            Task::FsDirCreate(fs::dir::Create { path: path.clone() })
        };
        let delete = Task::FsDirDelete(fs::dir::Delete { path });

        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                ExpectedStates::Exact => Ok(Some(produce)),
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(Some(produce)),
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => Ok(Some(produce)),
            },
        }
    }
}
