use crate::prelude::*;
use appporter_utils::{
    config_file::ConfigFile,
    error::{Error, OptionError},
};

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub(crate) install_preferences: InstallPreferences,
}

#[async_trait]
impl ConfigFile for Preferences {
    fn get_file_path() -> appporter_utils::error::Result<PathBuf> {
        let exe_path = appporter_utils::error::MapError::unknown(std::env::current_exe())?;
        let exe_dir =
            OptionError::ok_code(exe_path.parent(), Error::ExecutableDirectoryUnavailable)?;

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
                    install_path: {
                        PathBuf::from(
                            std::env::var("windir").map_or("C".to_owned(), |s| s[..1].to_owned()),
                        )
                        .join("AppPorter-Library")
                    },
                    desktop_shortcut: false,
                    registry_key: true,
                    start_menu_shortcut: true,
                    path_entries: false,
                },
                #[cfg(windows)]
                current_user: InstallOptions {
                    install_path: {
                        known_folders::get_known_folder_path(
                            known_folders::KnownFolder::LocalAppData,
                        )
                        .map(|local_app_data| {
                            local_app_data.join("Programs").join("AppPorter-Library")
                        })
                        .unwrap_or_default()
                    },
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
    pub(crate) install_path: PathBuf,
    pub(crate) desktop_shortcut: bool,
    pub(crate) registry_key: bool,
    pub(crate) start_menu_shortcut: bool,
    pub(crate) path_entries: bool,
}
