use crate::{
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::fs::ResPath},
    task::{Task, windows::fs},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct File {
    path: ResPath,
    content_path: Option<PathBuf>,
    tracked: Tracked,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Tracked {
    Hash(String),
}

#[async_trait]
impl Kind for File {
    async fn detect(self) -> Result<ExistingStates> {
        let path = self.path.resolve()?;
        let Ok(metadata) = tokio::fs::metadata(&path).await else {
            return Ok(ExistingStates::Missing);
        };
        if !metadata.is_file() {
            return Ok(ExistingStates::Broken);
        }

        match self.tracked {
            Tracked::Hash(hash) => {
                let content = tokio::fs::read(&path).await?;
                if blake3::hash(&content).to_hex().as_str() == hash {
                    Ok(ExistingStates::Exact)
                } else {
                    Ok(ExistingStates::Modified)
                }
            }
        }
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(Task::FsFileDelete(fs::file::Delete {
                    path: self.path.resolve()?,
                }))),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(Task::FsFileDelete(fs::file::Delete {
                    path: self.path.resolve()?,
                }))),
                ExpectedStates::Exact => match self.content_path {
                    Some(content_path) => Ok(Some(Task::FsFileCopy(fs::file::Copy {
                        from: content_path,
                        to: self.path.resolve()?,
                    }))),
                    _ => Err(Error::ResourceContentPathUnavailable),
                },
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(Task::FsFileDelete(fs::file::Delete {
                    path: self.path.resolve()?,
                }))),
                _ => match self.content_path {
                    Some(content_path) => Ok(Some(Task::FsFileCopy(fs::file::Copy {
                        from: content_path,
                        to: self.path.resolve()?,
                    }))),
                    _ => Err(Error::ResourceContentPathUnavailable),
                },
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => match self.content_path {
                    Some(content_path) => Ok(Some(Task::FsFileCopy(fs::file::Copy {
                        from: content_path,
                        to: self.path.resolve()?,
                    }))),
                    _ => Err(Error::ResourceContentPathUnavailable),
                },
            },
        }
    }
}
