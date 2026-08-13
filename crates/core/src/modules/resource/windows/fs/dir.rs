use crate::{
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::{
            self,
            fs::{ResPath, file::File},
        },
    },
    task::{
        Task,
        windows::fs::{self, dir::Delete},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Dir {
    path: ResPath,
    content_path: Option<PathBuf>,
    tracked: Vec<File>,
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

        let mut modified = false;
        for file in self.tracked {
            match file.detect().await? {
                ExistingStates::Exact => {}
                ExistingStates::Broken | ExistingStates::Missing | ExistingStates::Modified => {
                    modified = true;
                }
            }
        }

        Ok(if modified {
            ExistingStates::Modified
        } else {
            ExistingStates::Exact
        })
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(Task::FsDirDelete(fs::dir::Delete {
                    path: self.path.resolve()?,
                }))),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(Task::FsDirDelete(fs::dir::Delete {
                    path: self.path.resolve()?,
                }))),
                ExpectedStates::Exact => match self.content_path {
                    Some(content_path) => Ok(Some(Task::FsDirCopy(fs::dir::Copy {
                        from: content_path,
                        to: self.path.resolve()?,
                    }))),
                    _ => Err(Error::ResourceContentPathUnavailable),
                },
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(Task::FsDirDelete(fs::dir::Delete {
                    path: self.path.resolve()?,
                }))),
                _ => match self.content_path {
                    Some(content_path) => Ok(Some(Task::FsDirCopy(fs::dir::Copy {
                        from: content_path,
                        to: self.path.resolve()?,
                    }))),
                    _ => Err(Error::ResourceContentPathUnavailable),
                },
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => match self.content_path {
                    Some(content_path) => Ok(Some(Task::FsDirCopy(fs::dir::Copy {
                        from: content_path,
                        to: self.path.resolve()?,
                    }))),
                    _ => Err(Error::ResourceContentPathUnavailable),
                },
            },
        }
    }
}
