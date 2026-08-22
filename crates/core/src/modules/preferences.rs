use crate::{
    prelude::*,
    resource::windows::fs::{PathRoot, RelPath, ResPath},
};
use appporter_shared::config_file::ConfigFile;

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub(crate) install_preferences: InstallPreferences,
}

#[async_trait]
impl ConfigFile for Preferences {
    type Error = Error;

    fn get_file_path() -> Result<PathBuf> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path
            .parent()
            .code(Error::ExecutableDirectoryUnavailable)?;

        Ok(exe_dir.join("preferences.json"))
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            install_preferences: InstallPreferences {
                #[cfg(windows)]
                scope: Scope::CurrentUser,
                #[cfg(windows)]
                all_users: InstallOptions {
                    install_path: ResPath::new(
                        PathRoot::Custom(PathBuf::from(
                            std::env::var("windir")
                                .map_or("C:\\".to_owned(), |windir| format!("{}\\", &windir[..2])),
                        )),
                        RelPath::new(["AppPorter-Library"]).unwrap_or_default(),
                    ),
                    desktop_shortcut: false,
                    registry_key: true,
                    start_menu_shortcut: true,
                    path_entries: false,
                },
                #[cfg(windows)]
                current_user: InstallOptions {
                    install_path: ResPath::new(
                        PathRoot::Programs {
                            scope: Scope::CurrentUser,
                        },
                        RelPath::new(["AppPorter-Library"]).unwrap_or_default(),
                    ),
                    desktop_shortcut: false,
                    registry_key: true,
                    start_menu_shortcut: true,
                    path_entries: false,
                },
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallPreferences {
    #[cfg(windows)]
    pub(crate) scope: Scope,
    #[cfg(windows)]
    pub(crate) all_users: InstallOptions,
    #[cfg(windows)]
    pub(crate) current_user: InstallOptions,
}

#[cfg(windows)]
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallOptions {
    pub(crate) install_path: ResPath,
    pub(crate) desktop_shortcut: bool,
    pub(crate) registry_key: bool,
    pub(crate) start_menu_shortcut: bool,
    pub(crate) path_entries: bool,
}
