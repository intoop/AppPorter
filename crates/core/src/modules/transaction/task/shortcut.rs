use appporter_shared::types::Scope;
use appporter_utils::{env::Env, shortcut};

use crate::{
    prelude::*,
    transaction::{TransactionError, TransactionResult},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShortcutTask {
    Create {
        shortcut_dir_path: ShortcutPath,
        shortcut_name: String,
        shortcut_icon_path: Option<String>,
        target_path: PathBuf,
    },
    Delete {
        shortcut_path: ShortcutPath,
        shortcut_name: String,
    },
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShortcutPath {
    Desktop,
    StartMenu { scope: Scope, id: String },
    Library,
    StartUp,
    Custom(PathBuf),
}

impl ShortcutTask {
    pub(super) async fn execute(&self) -> TransactionResult<()> {
        match self {
            ShortcutTask::Create {
                shortcut_dir_path,
                shortcut_name,
                shortcut_icon_path,
                target_path,
            } => shortcut::create(
                &shortcut_dir_path
                    .resolve()
                    .await
                    .ok_or(TransactionError::ResolveShortcutPath)?,
                shortcut_name,
                shortcut_icon_path.as_deref(),
                target_path.to_str().ok_or(TransactionError::InvalidPath)?,
            )
            .map_err(|e| TransactionError::CreateShortcut(e.into())),
            ShortcutTask::Delete {
                shortcut_path,
                shortcut_name,
            } => shortcut::delete(
                shortcut_path
                    .resolve()
                    .await
                    .ok_or(TransactionError::ResolveShortcutPath)?,
                shortcut_name,
            )
            .await
            .map_err(|e| TransactionError::DeleteShortcut(e.into())),
        }
    }
}

impl ShortcutPath {
    async fn resolve(&self) -> Option<PathBuf> {
        match self {
            ShortcutPath::Desktop => dirs::desktop_dir(),
            ShortcutPath::StartMenu { scope, id } => Some({
                let env = Env::read().await.ok()?;
                match scope {
                    Scope::CurrentUser => PathBuf::from(format!(
                        r"{}:\Users\{}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                        env.system_drive_letter.to_string_lossy(),
                        env.username,
                        id,
                    )),
                    Scope::AllUsers => PathBuf::from(format!(
                        r"{}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                        env.system_drive_letter.to_string_lossy(),
                        id,
                    )),
                }
            }),
            ShortcutPath::Library => todo!(),
            ShortcutPath::StartUp => todo!(),
            ShortcutPath::Custom(path) => Some(path.clone()),
        }
    }
}
