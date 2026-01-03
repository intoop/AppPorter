use appporter_shared::types::Scope;
use appporter_utils::path_shim;

use super::*;
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PathShimTask {
    Add {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
        target_path: PathBuf,
        is_gui: bool,
    },
    Delete {
        scope: Scope,
        main_library_path: PathBuf,
        name: String,
    },
}

impl PathShimTask {
    pub(super) async fn execute(&self) -> TransactionResult<()> {
        match self {
            PathShimTask::Add {
                scope,
                main_library_path,
                name,
                target_path,
                is_gui,
            } => {
                path_shim::init(*scope, main_library_path)
                    .map_err(TransactionError::AddToPathShim)?;

                path_shim::add(*scope, main_library_path, name, target_path, *is_gui)
                    .await
                    .map_err(TransactionError::AddToPathShim)?;
                Ok(())
            }

            PathShimTask::Delete {
                scope,
                main_library_path,
                name,
            } => {
                path_shim::delete(*scope, main_library_path, name)
                    .await
                    .map_err(TransactionError::AddToPathShim)?;
                Ok(())
            }
        }
    }
}
