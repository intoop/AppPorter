use crate::{
    instance::ExecutableType,
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::fs::ResPath},
    task::{Task, windows::path_shim},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathShim {
    pub(crate) scope: Scope,
    pub(crate) executable_type: ExecutableType,
    pub(crate) name: String,
    pub(crate) path: ResPath,
}

#[async_trait]
impl Kind for PathShim {
    async fn detect(self) -> Result<ExistingStates> {
        let main_library_path: PathBuf = todo!();

        let path_shim_path = main_library_path.join("path_shim").join(match self.scope {
            Scope::CurrentUser => "user",
            Scope::AllUsers => "system",
        });
        let bin_path = path_shim_path.join(format!("{}.exe", self.name));
        let shim_config_path = path_shim_path
            .join("config")
            .join(format!("{}.shim", self.name));

        let bin_exists = tokio::fs::metadata(&bin_path).await.is_ok();
        let Ok(target_path_str) = tokio::fs::read_to_string(&shim_config_path).await else {
            return Ok(if bin_exists {
                ExistingStates::Broken
            } else {
                ExistingStates::Missing
            });
        };
        if !bin_exists {
            return Ok(ExistingStates::Broken);
        }

        if target_path_str == self.path.resolve()? {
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
        let main_library_path: PathBuf = todo!();

        let add = Task::PathShimAdd(path_shim::Add {
            scope: self.scope,
            main_library_path: main_library_path.clone(),
            name: self.name.clone(),
            target_path: self.path.resolve()?,
            executable_type: self.executable_type,
        });
        let delete = Task::PathShimDelete(path_shim::Delete {
            scope: self.scope,
            main_library_path,
            name: self.name,
        });

        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                ExpectedStates::Exact => Ok(Some(add)),
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(Some(add)),
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => Ok(Some(add)),
            },
        }
    }
}
